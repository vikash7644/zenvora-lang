# Installing QORVYNT

QORVYNT is currently a pre-1.0, Rust-hosted language project. Use a published prototype release for ordinary use; build from source only when developing the compiler.

## Download a release

1. Open the [GitHub Releases](https://github.com/vikash7644/zenvora-lang/releases) page.
2. Choose an available archive matching your operating system and CPU architecture.
3. Download and extract the archive.
4. Open a terminal in the extracted directory and run the CLI.

Expected first-program command:

    qorvynt run hello.qv

On Windows, the executable may be named qorvynt.exe:

    .\qorvynt.exe run hello.qv

Use the exact asset names and instructions attached to the release. If no suitable release asset is published, do not assume a binary exists for your platform.

## Build from source (contributors)

Install a supported Rust toolchain, clone the repository, and inspect the current workspace instructions:

    git clone https://github.com/vikash7644/zenvora-lang.git
    cd zenvora-lang
    cargo build --release

Run the compiler's tests with:

    cargo test

The repository contains additional standalone workspace components and dedicated CI workflows. Follow CONTRIBUTING.md and the relevant workflow before assuming the root commands validate every component.

## Your first program

Create hello.qv:

    print("Hello, QORVYNT!")

Then run:

    qorvynt run hello.qv

If a command or syntax differs in the binary you downloaded, consult that release's notes and the current language guide.

## Current limitations

QORVYNT is not yet a stable 1.0 release. The browser page is a limited syntax demo, not the canonical compiler. See KNOWN_LIMITATIONS.md before using it for important workloads.
