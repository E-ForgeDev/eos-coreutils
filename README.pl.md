<p align="center"><img src=".github/readme/banner.pl.svg" alt="eos-coreutils: Podstawowe polecenia E-OS" width="100%"></p>

![fork of: redox-os/coreutils](.github/readme/fork.svg) ![license: MIT](.github/readme/license.svg) ![branch: master](.github/readme/branch.svg)

[**E-OS**](https://gitlab.com/E-ForgeDev/e-os) · [**Upstream**](https://gitlab.redox-os.org/redox-os/coreutils) · [**English**](README.md)

Małe polecenia, które są zawsze pod ręką: `ls`, `cp`, `cat`, `shutdown` i inne.

## Miejsce w systemie

```text
eos-ion → eos-coreutils
```

## Co zmieniliśmy i dlaczego

| Obszar | Zmiana | Po co |
|---|---|---|
| `shutdown` | Zapisuje wszystko na dysk, zanim komputer się zatrzyma | Ostatnio zapisane pliki nie przepadają |

To najważniejsze zmiany. Wszystko, co dodaliśmy, jest w [historii gałęzi `master`](https://gitlab.com/E-ForgeDev/eos-coreutils/-/commits/master).

## Budowa

Buduje je główne repozytorium jako część systemu, według [`recipes/core/coreutils/recipe.toml`](https://gitlab.com/E-ForgeDev/e-os/-/blob/main/recipes/core/coreutils/recipe.toml):

```sh
git clone https://gitlab.com/E-ForgeDev/e-os.git && cd e-os
bash scripts/eos-build.sh x86_64
```

---

[Zgłoś lukę w zabezpieczeniach](https://gitlab.com/E-ForgeDev/e-os/-/blob/main/SECURITY.md) · MIT, jak upstream · Rozwijane na GitLabie, kopia na GitHubie
