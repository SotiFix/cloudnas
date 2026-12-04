# OS foundation

CloudNAS will ship its own installation media, boot chain configuration, system identity and lifecycle. Its first hardware target is x86_64. Debian supplies the kernel and runtime. CloudNAS controls administration and recovery independently of Synology firmware, hardware identifiers and XPEnology loaders.

| Layer | Owns | Boundary |
| --- | --- | --- |
| 1. Hardware | CPU, firmware, NICs, HBAs and disks, including virtual devices | Kernel drivers enumerate devices. Persistent identity must survive enumeration changes |
| 2. Linux kernel | Scheduling, memory isolation, networking, block devices, MD, filesystems and namespaces | Exposes syscalls and controlled device interfaces to the runtime |
| 3. System runtime | systemd, udev, journald, networkd, mounts and service accounts | Provides lifecycle and OS primitives to workers |
| 4. CloudNAS Core | Shared version metadata today. Future typed IDs, validation rules and protocol types | Create focused libraries when consumers exist. Keep device access, transports and databases outside shared types |
| 5. Management agent | Authorization, explicit confirmations, durable jobs and coordination of domain workers | Local typed IPC. Storage, network and update workers own their execution logic |
| 6. CloudNAS API | Authenticated REST interface, request limits and mapping to typed operations | Runs under its own UID. Returns job identifiers and status |
| 7. CloudNAS Desktop | Browser assets and administrative workflows | Uses REST with the signed-in administrator's rights. DCUI is a separate local client |
| 8. CloudNAS Applications | Planned signed packages and isolated workloads such as file sharing | Request scoped volume and network grants. Keep application data-plane traffic outside the management API |

For a future inventory request, the API authenticates the caller, the agent checks inventory permission, and the storage worker returns device IDs and observed state. For mutations, the agent also binds approval to the target and journals the job before dispatch. An API timeout must allow the caller to query the same job.

Open implementation choices include the identity provider, IPC wire encoding, durable database engine, application manifest and package sandbox. Define these before implementing their corresponding services.
