# Sourced by the packaging scripts. VERSION may be a tag (v1.2.3); defaults to Cargo.toml.
VERSION=${VERSION:-$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)}
VERSION=${VERSION#v}
