<p align="center"><img src=".github/readme/banner.svg" alt="eos-coreutils: Basic commands of E-OS" width="100%"></p>

![fork of: redox-os/coreutils](.github/readme/fork.svg) ![license: MIT](.github/readme/license.svg) ![branch: master](.github/readme/branch.svg)

[**E-OS**](https://gitlab.com/E-ForgeDev/e-os) · [**Upstream**](https://gitlab.redox-os.org/redox-os/coreutils) · [**Polski**](README.pl.md)

The small commands that are always there: `ls`, `cp`, `cat`, `shutdown` and others.

## Place in the system

```text
eos-ion → eos-coreutils
```

## What we changed and why

| Area | Change | Why |
|---|---|---|
| `shutdown` | Writes everything to the disk before the machine stops | The last saved files are not lost |

These are the main ones. Everything we added is in the [history of `master`](https://gitlab.com/E-ForgeDev/eos-coreutils/-/commits/master).

## Build

The main repository builds it as part of the system, from [`recipes/core/coreutils/recipe.toml`](https://gitlab.com/E-ForgeDev/e-os/-/blob/main/recipes/core/coreutils/recipe.toml):

```sh
git clone https://gitlab.com/E-ForgeDev/e-os.git && cd e-os
bash scripts/eos-build.sh x86_64
```

---

[Report a vulnerability](https://gitlab.com/E-ForgeDev/e-os/-/blob/main/SECURITY.md) · MIT, as upstream · Developed on GitLab, copied to GitHub
