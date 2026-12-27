#!/bin/sh
set -eu
cd "$(dirname "$0")/.."

run_task() {
    printf '\n> cargo make %s\n' "$1"
    cargo make "$1"
}

check_site() {
    run_task build-blog
    run_task test-frontend
}

case "${#}:${1-}" in
    1:rust) run_task check ;;
    1:site) check_site ;;
    0:|1:all)
        run_task check
        check_site
        ;;
    *)
        echo 'Usage: sh scripts/blog-check.sh [rust|site|all]' >&2
        exit 2
        ;;
esac

git diff --check
git diff --cached --check
