# Cargo Enforce Shared Workspace Dependencies

Very simple tool to quickly check that all packages
in a workspace either reference the workspace dependency
list **or** other crates in the workspace.

## Usage

From the root of your cargo workspace, run:

```sh
cargo-enforce-shared-workspace-deps
```

## Installation

Currently this can only be installed from source
or from cargo.

### From Cargo

```sh
cargo install cargo-enforce-shared-workspace-deps
```

### From Source

```sh
git clone https://github.com/benfalk/cargo-enforce-shared-workspace-deps
cd cargo-enforce-shared-workspace-deps
cargo install --path=.
```
