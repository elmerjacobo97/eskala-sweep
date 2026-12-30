# Security

sweep removes files, so a bug that makes it remove the wrong thing is a security problem, not just a bug.

## Reporting a problem

Report it privately through [GitHub's private vulnerability reporting](https://github.com/elmerjacobo97/eskala-sweep/security/advisories/new). Please do not open a public issue first.

Include the `sweep --version`, the command you ran, and the plan or `--json` output that shows the problem. Remove anything personal from paths. This is a one-person project: expect a first answer within about a week.

Only the latest release is fixed.

## What counts

- sweep removing, or planning to remove, something outside what the command describes
- Getting around a protected path, the ignore list (`~/.config/sweep/ignore`), the in-use check or the confirmation
- Following a symlink out of the folder being cleaned
- Anything that deletes without `--apply` or `-i`, or deletes for good without `--permanent` (other than the package uninstall that `sweep tools` announces and the cleanups `sweep prune` lists)
- Problems in `install.sh`, the release files or the Homebrew formula

## How sweep protects your files

- Removing commands are dry runs until `--apply` (or a confirmed `-i` pick), and items go to the Trash by default. The exception is `sweep tools`: a tool installed by Homebrew, npm, uv, pipx or cargo is removed by that manager, which does not use the Trash. Likewise `sweep prune`: it runs the listed cleanup commands of Docker, pnpm, Homebrew and `simctl`, never on a Docker host or builder that is not this Mac, and never on containers or volumes.
- Each item is checked again against the live disk right before it is removed.
- `sweep scan -i` only removes to the Trash, and only the user's own files: not `~/Library`, hidden items, the inside of packages, or anything outside the home folder and external disks.
- `sweep undo` only moves items out of a Trash folder, only the same file it put there, and never over something that exists.
- System folders, your home folder, `~/Library`, `~/Documents`, `~/.ssh` and similar are never removed.
- Symlinks are not followed. Items in use are skipped by `clean`.
- sweep never asks for `sudo`, and `unsafe` Rust is forbidden in the workspace.

The details are in the [Safety section of the README](README.md#safety).

## Checking a download

Every release publishes `SHA256SUMS`, and `install.sh` verifies it. The binaries are not signed or notarized by Apple. The checksum detects a damaged or swapped download, not a compromised release.
