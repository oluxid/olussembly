# OLUSSEMBLY

OLUSSEMBLY is a custom assembly language project, initially targeting Intel x86-64.

The first implementation of the toolchain is written in Rust. Rust is the implementation language for the bootstrap assembler; it does not define the OLUSSEMBLY language itself.

## Current status

The initial Rust prototype contains:

- A lexer for identifiers, numeric literals, strings, punctuation, newlines, and `//` comments.
- A structural parser for `PROGRAM`, `SECTION`, `FUNCTION`, `ENDFUNCTION`, `MAIN`, `ENDMAIN`, and `ENTRY`.
- A small command-line program that reads one source file and validates its structure.

This is an early lexer/parser milestone. It does **not** generate machine code yet.

## Example

```asm
PROGRAM Hello

SECTION CODE

FUNCTION start
    MOV RAX, 42
    RET
ENDFUNCTION

ENTRY start
```

## Build and run

Requires a Rust toolchain.

```sh
cargo test
cargo run -- examples/hello.olu
```

## Direction

The long-term goal is for OLUSSEMBLY to become self-hosting: the assembler will eventually be rewritten in OLUSSEMBLY itself. The Rust implementation is a bootstrap, not a permanent language requirement.
