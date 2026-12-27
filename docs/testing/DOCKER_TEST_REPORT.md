# Docker test report

Date: 2026-12-27

## Result

**BLOCKED** — Docker Desktop is open, but the command process is confined by the current sandbox and cannot connect to the Docker Engine Unix socket. No image tags were pulled, no containers were created, and no application code ran inside a distribution container.

## Commands executed

| Command | Status | Result |
| --- | --- | --- |
| `docker version` | BLOCKED | Client reports Docker 29.10.1; server connection is denied at `unix:///home/kazue/.docker/desktop/docker.sock`. |
| `docker info` | BLOCKED | Same Docker Desktop socket permission error. |
| `docker context ls` | PARTIAL | `desktop-linux` is active and points to `/home/kazue/.docker/desktop/docker.sock`; `default` points to `/var/run/docker.sock`. |
| `docker ps` | BLOCKED | Permission denied connecting to the active Desktop socket. |
| `docker run --rm hello-world` | BLOCKED | Failed before image lookup/start: permission denied connecting to the active Desktop socket. |
| `docker context inspect desktop-linux` | PASS | Endpoint is the expected Docker Desktop Unix socket. |
| `docker context inspect default` | PASS | Endpoint is `/var/run/docker.sock`. |
| `stat -c '%A %U:%G %n' ...` | PARTIAL | Desktop socket exists and is owned by current user (`srwxr-xr-x kazue:kazue`). Default socket is `srw-rw---- nobody:nobody`. Both are denied to the CLI process. |
| `docker desktop status` | BLOCKED | Could not retrieve status; plugin also cannot write its host log under read-only `/home/kazue/.docker/desktop/log/host`. |

No socket permissions were changed. The Docker context endpoint is present; the failure is at the sandboxed process’s socket access, before Docker Engine can answer. The default socket is not a usable fallback either.

## Distribution matrix

No exact image tags were selected or used. This is intentional: image pulls and container starts could not be verified, and no distro was silently substituted.

| Distribution | Exact tag used | Status | Application test |
| --- | --- | --- | --- |
| Ubuntu | None | BLOCKED | NOT TESTED |
| Debian | None | BLOCKED | NOT TESTED |
| Arch Linux | None | BLOCKED | NOT TESTED — the host is Arch but is not a container test |
| Fedora | None | BLOCKED | NOT TESTED |
| Rocky Linux | None | BLOCKED | NOT TESTED |
| AlmaLinux | None | BLOCKED | NOT TESTED |
| openSUSE | None | BLOCKED | NOT TESTED |
| Alpine Linux | None | BLOCKED | NOT TESTED |
| Void Linux | None | BLOCKED | NOT TESTED |
| Gentoo | None | BLOCKED | NOT TESTED |
| NixOS | None | BLOCKED | NOT TESTED |
| Slackware | None | BLOCKED | NOT TESTED |

NixOS and Slackware should receive VM-based validation if maintained, suitable container images cannot exercise their real package environments. This has not been attempted.

## Migration scenarios

All requested source/destination scenarios remain **BLOCKED**: Ubuntu → Debian, Debian → Ubuntu, Arch → Fedora, Fedora → Ubuntu, Ubuntu → Arch, openSUSE → Ubuntu, Alpine → Debian, Void → Ubuntu, Gentoo → Fedora, and NixOS → Ubuntu. None of the actual backend backup, integrity, parse, mapping, preview, or restore operations ran inside containers in this pass.

## Required follow-up

The command runner needs authorized access to Docker Desktop’s socket (or a Docker-enabled CI runner). After that access is available, use maintained tags resolved from the image publishers, record the selected tags, and run the actual DistroMigrator Rust test binary and source/destination migration scenarios. No container result should be inferred from the current host or unit fixtures.

The later Arch Linux + Hyprland phase explicitly prohibited Docker, so no Docker command was run as part of that phase. The earlier socket-blocked results above remain the latest actual Docker evidence.


## Later final blocker-resolution phase

On 2026-12-27 the user explicitly stated Docker testing was not required. No Docker commands were run in that phase. All Docker daemon and distribution-matrix results above remain historical results from the earlier Docker attempt; this later phase did not alter them.

## Host environment validation phase

Docker was explicitly out of scope. No Docker commands or containers were used in this phase.
