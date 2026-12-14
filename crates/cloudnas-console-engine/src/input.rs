//! CN-015. Pure console navigation. Intents never authorize system operations.

pub const SUPPORT: &str = "View Support Information";

pub const MENU: [&str; 10] = [
    "Configure Password",
    "Configure Management Network",
    "Restart Management Network",
    "Test Management Network",
    "Network Restore Options",
    "Configure Keyboard",
    "Troubleshooting Options",
    "View System Logs",
    SUPPORT,
    "Reset System Configuration",
];

pub const POWER: [&str; 2] = ["Shut Down", "Restart"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    F1,
    F2,
    F11,
    F12,
    Up,
    Down,
    Left,
    Right,
    Enter,
    Escape,
    Tab,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Modifiers {
    pub alt: bool,
    pub ctrl: bool,
    pub shift: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KeyEvent {
    pub key: Key,
    pub modifiers: Modifiers,
    pub repeat: bool,
}

impl KeyEvent {
    pub fn press(key: Key) -> Self {
        Self {
            key,
            modifiers: Modifiers::default(),
            repeat: false,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Purpose {
    Customize,
    Power,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Screen {
    #[default]
    Welcome,
    Authenticate(Purpose),
    Customization,
    Power,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VirtualConsole {
    Shell,
    Dcui,
    Information,
    KernelLogs,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Intent {
    Authenticate(Purpose),
    SelectMenu(usize),
    SelectPower(usize),
    Switch(VirtualConsole),
}

/// Correlation within one Console instance. This carries no credentials.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AuthRequest {
    sequence: u64,
    purpose: Purpose,
}

#[derive(Debug, Default)]
pub struct Console {
    screen: Screen,
    selected: usize,
    password_focused: bool,
    denied: bool,
    sequence: u64,
    pending: Option<AuthRequest>,
}

impl Console {
    pub fn screen(&self) -> Screen {
        self.screen
    }

    pub fn selected(&self) -> usize {
        self.selected
    }

    pub fn password_focused(&self) -> bool {
        self.password_focused
    }

    pub fn authentication_denied(&self) -> bool {
        self.denied
    }

    pub fn pending_auth(&self) -> Option<AuthRequest> {
        self.pending
    }

    /// The host calls this with the request captured when authentication began.
    /// A delayed response must not unlock a subsequent dialog, even for the same purpose.
    pub fn authentication_result(&mut self, request: AuthRequest, granted: bool) {
        if self.pending != Some(request) {
            return;
        }
        self.pending = None;
        self.password_focused = false;
        self.denied = !granted;
        if granted {
            self.screen = match request.purpose {
                Purpose::Customize => Screen::Customization,
                Purpose::Power => Screen::Power,
            };
        }
    }

    /// Return to the welcome screen on cancellation, timeout or session loss.
    pub fn reset(&mut self) {
        self.screen = Screen::Welcome;
        self.denied = false;
        self.selected = 0;
        self.password_focused = false;
        self.pending = None;
    }

    pub fn handle(&mut self, event: KeyEvent) -> Option<Intent> {
        use Key::*;
        let KeyEvent {
            key,
            modifiers,
            repeat,
        } = event;
        if modifiers.ctrl
            || (modifiers.shift && (modifiers.alt || key != Tab))
            || (repeat && !matches!(key, Up | Down | Left | Right))
        {
            return None;
        }
        if modifiers.alt {
            return Some(Intent::Switch(match key {
                F1 => VirtualConsole::Shell,
                F2 => VirtualConsole::Dcui,
                F11 => VirtualConsole::Information,
                F12 => VirtualConsole::KernelLogs,
                _ => return None,
            }));
        }
        match (self.screen, key) {
            (_, Escape) => self.reset(),
            (Screen::Welcome, F2) => self.screen = Screen::Authenticate(Purpose::Customize),
            (Screen::Welcome, F12) => self.screen = Screen::Authenticate(Purpose::Power),
            (Screen::Authenticate(_), Tab) if self.pending.is_none() => {
                self.password_focused = !self.password_focused;
            }
            (Screen::Authenticate(purpose), Enter) if self.pending.is_none() => {
                self.sequence = self.sequence.checked_add(1)?;
                self.denied = false;
                self.pending = Some(AuthRequest {
                    sequence: self.sequence,
                    purpose,
                });
                return Some(Intent::Authenticate(purpose));
            }
            (Screen::Customization, Up) | (Screen::Power, Up | Left) => {
                self.selected = self.selected.saturating_sub(1);
            }
            (Screen::Customization, Down) => {
                self.selected = (self.selected + 1).min(MENU.len() - 1)
            }
            (Screen::Power, Down | Right) => {
                self.selected = (self.selected + 1).min(POWER.len() - 1)
            }
            (Screen::Customization, Enter) => return Some(Intent::SelectMenu(self.selected)),
            (Screen::Power, Enter) => return Some(Intent::SelectPower(self.selected)),
            _ => {}
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Key::*;

    fn submit(console: &mut Console, key: Key, purpose: Purpose) -> AuthRequest {
        assert_eq!(console.handle(KeyEvent::press(key)), None);
        assert_eq!(console.screen(), Screen::Authenticate(purpose));
        assert_eq!(
            console.handle(KeyEvent::press(Enter)),
            Some(Intent::Authenticate(purpose))
        );
        console
            .pending_auth()
            .expect("submission created a request")
    }

    #[test]
    fn cancel_and_retry_rejects_stale_authentication() {
        let mut console = Console::default();
        let first = submit(&mut console, F2, Purpose::Customize);
        assert_eq!(console.handle(KeyEvent::press(Enter)), None);
        console.handle(KeyEvent::press(Escape));
        assert_eq!(console.screen(), Screen::Welcome);
        let second = submit(&mut console, F2, Purpose::Customize);
        console.authentication_result(first, true);
        assert_eq!(console.pending_auth(), Some(second));
        console.authentication_result(second, false);
        assert_eq!(console.screen(), Screen::Authenticate(Purpose::Customize));
        assert_eq!(console.pending_auth(), None);
        console.authentication_result(second, true);
        assert_eq!(console.screen(), Screen::Authenticate(Purpose::Customize));
    }

    #[test]
    fn menu_navigation_is_bounded_and_resets_on_escape() {
        let mut console = Console::default();
        let request = submit(&mut console, F2, Purpose::Customize);
        console.authentication_result(request, true);
        assert_eq!(console.screen(), Screen::Customization);
        console.handle(KeyEvent::press(Up));
        for index in 0..MENU.len() {
            assert_eq!(
                console.handle(KeyEvent::press(Enter)),
                Some(Intent::SelectMenu(index))
            );
            console.handle(KeyEvent {
                repeat: true,
                ..KeyEvent::press(Down)
            });
        }
        assert_eq!(console.selected(), MENU.len() - 1);
        console.handle(KeyEvent::press(Escape));
        assert_eq!(console.selected(), 0);
        assert_eq!(console.screen(), Screen::Welcome);
    }

    #[test]
    fn power_requires_its_own_authentication_and_ignores_repeated_enter() {
        let mut console = Console::default();
        let old = submit(&mut console, F2, Purpose::Customize);
        console.reset();
        let request = submit(&mut console, F12, Purpose::Power);
        console.authentication_result(old, true);
        assert_eq!(console.screen(), Screen::Authenticate(Purpose::Power));
        console.authentication_result(request, true);
        assert_eq!(console.screen(), Screen::Power);
        console.handle(KeyEvent::press(Right));
        assert_eq!(
            console.handle(KeyEvent {
                repeat: true,
                ..KeyEvent::press(Enter)
            }),
            None
        );
        assert_eq!(
            console.handle(KeyEvent::press(Enter)),
            Some(Intent::SelectPower(1))
        );
        console.handle(KeyEvent::press(Left));
        assert_eq!(console.selected(), 0);
    }

    #[test]
    fn tab_toggles_auth_focus_and_escape_clears_it() {
        let mut console = Console::default();
        console.handle(KeyEvent::press(F2));
        console.handle(KeyEvent::press(Tab));
        assert!(console.password_focused());
        console.handle(KeyEvent::press(Escape));
        assert!(!console.password_focused());
    }

    #[test]
    fn modified_function_keys_cannot_open_auth_dialogs() {
        let mut console = Console::default();
        for (key, vt) in [
            (F1, VirtualConsole::Shell),
            (F2, VirtualConsole::Dcui),
            (F11, VirtualConsole::Information),
            (F12, VirtualConsole::KernelLogs),
        ] {
            let mut event = KeyEvent::press(key);
            event.modifiers.alt = true;
            assert_eq!(console.handle(event), Some(Intent::Switch(vt)));
            event.modifiers.ctrl = true;
            assert_eq!(console.handle(event), None);
            assert_eq!(console.screen(), Screen::Welcome);
        }
    }
}
