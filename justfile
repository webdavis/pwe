check:
    scripts/verify-no-comments.sh
    shasum -a 256 -c --status docs/architecture.sha256 || { echo "docs/architecture.json changed: run just diagram"; false; }
    cargo fmt --check
    stylua --check lua lua-tests rex
    cargo clippy --all-targets -- -D warnings
    cargo test --lib --bins
    for test in lua-tests/*.lua; do luajit "$test" || exit 1; done

diagram:
    scripts/generate-architecture-diagram.sh

check-omp-extension:
    cd extensions/omp && bun install --frozen-lockfile && bun run verify

e2e:
    scripts/e2e-omp.sh
