# Planned system services

These are service contracts for future implementations. Phase 02 installs zero units. systemd ordering (After) and activation (Requires or Wants) must be expressed separately. Wait for an actual ready socket or readiness notification before dispatching work.

| Unit | Starts when | Identity and authority | Failure and recovery |
| --- | --- | --- | --- |
| cloudnas-agent.service | Local filesystems and verified persistent state are mounted | Privileged local coordinator. Owns state, policy and IPC, no public listener. Delegate device writes | Reopen journal and reconcile uncertain jobs against observed state before accepting conflicting work |
| cloudnas-storage.service | Agent available, udev inventory usable | Dedicated worker with access granted to enrolled devices for a specific job. Scope privileged mount/MD operations to an audited helper | Rescan by stable ID. Mark missing pools degraded and suppress writes on ambiguity |
| cloudnas-network.service | Agent and base networkd available, independent of external connectivity | Dedicated worker authorized for managed links and required network administration operations | Apply trial configuration with a local rollback deadline. Restore last known-good settings on timeout |
| cloudnas-monitor.service | Local telemetry sources available, agent optional | Unprivileged read-only metrics account with bounded journal access | Drop stale samples and reconnect with backoff. Never block boot on monitoring |
| cloudnas-update.service | Start on an authorized job after state and target slot verification | Worker may stage downloads. Restricted activation helper writes only the inactive system slot and boot metadata | Keep active slot bootable. Clear incomplete staging only after reconciling recorded digests |
| cloudnas-api.service | Agent ready and configured management listener available | Dedicated cloudnas-api UID, no block devices, host capabilities or shell execution | Stop serving privileged requests if IPC fails. Return unavailable and reconnect |
| cloudnas-dcui.service | Local console and runtime ready. Agent is a soft dependency | Dedicated local client with authenticated operator session. Read-only diagnostics available when agent is down | Restart on failure with rate limiting. Preserve access to OS recovery independently |

Set bounded on-failure restarts and start-rate limits. The agent records operation ID, caller, intent, target and outcome durably. Workers serialize conflicting jobs per resource and return the existing result on duplicate requests. After a crash, a worker that cannot establish whether a write completed must suspend that job for operator inspection. A service restart alone never authorizes another destructive action.
