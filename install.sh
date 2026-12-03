#!/bin/sh
# Installe (ou désinstalle) les thèmes tartan livrés : themes/<famille>/*.css
# dans le dossier de données freedesktop, où Wasabi et Cracotte les trouvent.
#
#   ./install.sh                    # dans ~/.local/share/tartan (sans sudo)
#   sudo ./install.sh               # dans /usr/local/share/tartan
#   ./install.sh --prefix /opt/tartan
#   ./install.sh --uninstall        # retire ces fichiers, et eux seuls
#
# DESTDIR (variable d'environnement) est respecté, pour les créateurs de paquets.
set -eu

usage() {
    cat <<'USAGE'
Utilisation : install.sh [--prefix DOSSIER] [--uninstall]

  --prefix DOSSIER  emplacement d'installation (défaut : ~/.local, ou
                    /usr/local en root) ; les thèmes vont dans DOSSIER/share/tartan
  --uninstall       retirer les fichiers installés par ce script
USAGE
}

root_dir=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
if [ "$(id -u)" -eq 0 ]; then prefix=/usr/local; else prefix="$HOME/.local"; fi
action=install
while [ $# -gt 0 ]; do
    case "$1" in
        --prefix) [ $# -ge 2 ] || { usage >&2; exit 2; }; prefix=$2; shift 2 ;;
        --prefix=*) prefix=${1#--prefix=}; shift ;;
        --uninstall) action=uninstall; shift ;;
        -h | --help) usage; exit 0 ;;
        *) usage >&2; exit 2 ;;
    esac
done
case "$prefix" in
    /*) ;;
    *) echo "Le préfixe doit être un chemin absolu : $prefix" >&2; exit 2 ;;
esac

destdir=${DESTDIR:-}
target="$destdir$prefix/share/tartan"

count=0
for file in "$root_dir"/themes/*/*.css; do
    [ -f "$file" ] || continue
    family=$(basename "$(dirname "$file")")
    name=$(basename "$file")
    if [ "$action" = uninstall ]; then
        if [ -e "$target/$family/$name" ]; then
            rm -f -- "$target/$family/$name"
            rmdir -- "$target/$family" 2>/dev/null || true
            count=$((count + 1))
        fi
    else
        install -Dm644 "$file" "$target/$family/$name"
        count=$((count + 1))
    fi
done

if [ "$action" = uninstall ]; then
    rmdir -- "$target" 2>/dev/null || true
    echo "Thèmes tartan retirés de $target ($count fichiers ; vos propres thèmes sont conservés)."
else
    echo "Thèmes tartan installés dans $target ($count fichiers)."
fi
