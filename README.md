# VRYON
### Versatile Runtime and Yield-Oriented Notation

**An extensible, high-performance programming language designed for building games, applications, simulations and systems software.**

> VRYON aims to combine native performance, expressive syntax and an extensible development ecosystem.

---

## About VRYON

VRYON is an ambitious programming language project focused on creating a powerful, flexible and extensible language.

The goal is to provide developers with the performance and control needed for demanding applications, while introducing a distinctive syntax and an ecosystem that can grow alongside the language.

VRYON is being designed with several principles in mind:

- **Performance:** Aim for performance comparable to optimised native languages such as C++.
- **Extensibility:** Allow specialised native packages to extend the language.
- **Flexibility:** Support everything from small programs to complex applications.
- **Developer experience:** Provide useful tooling, clear diagnostics and a growing library ecosystem.
- **Control:** Give developers predictable control over memory, execution and program behaviour.

## Core Concepts

### 1. Native Packages (NPs)

Native Packages extend VRYON with specialised functionality.

Unlike ordinary libraries, native packages can introduce specialised syntax, types, compiler features and domain-specific capabilities.

Planned examples:

- `game-making` – Game development.
- `graphics` – Rendering and GPU functionality.
- `audio` – Audio processing.
- `physics` – Physics simulation.
- `networking` – Network communication.
- `package-building` – Creating and extending VRYON packages.

### 2. Local Libraries (LLs)

Local Libraries provide reusable functionality without normally changing the language itself.

Planned examples:

- `mathematics`
- `geometry`
- `statistics`
- `algorithms`
- `data-structures`
- `linear-algebra`
- `image-processing`

### 3. VRYON Package Manager (VPM)

VPM will manage the installation, updating and distribution of Native Packages and Local Libraries.

Planned capabilities include:

- Automatic dependency resolution.
- Package installation and removal.
- Version management.
- Dependency inspection.
- Package building and publishing.

### 4. Module System

VRYON uses `.vry` source files and `.vri` interface files.

The intention is to allow developers to organise large projects into separate modules, expose public declarations and manage dependencies between files.

The compiler is intended to generate `.vri` interfaces automatically, while also allowing developers to create them manually.

### 5. Event System

VRYON is being designed with an event system using concepts such as:

- `eve` – Declare an event.
- `expect` – Register an event listener.
- `call` – Trigger an event.

This is intended to support communication between separate modules and systems.

---

## Example Syntax

The following examples demonstrate the proposed direction of VRYON syntax. They are design examples, not guaranteed to compile yet.

**Variable declaration:**

```rust
make mut pub health(int) := 100;
make constant pub PI(f64) :: 3.1415926535;
```

**Structure declaration:**

```rust
make pub struct Player => {
    make local mut health(int) := 100;
    make local mut speed(float) := 250.0;
}
```

**Function declaration:**

```rust
make pub fn calculate() (int) => {
    return 25;
}
```

---

## Development

VRYON is currently in its design and early development stage.

The compiler is planned to be implemented in Rust, with a native compilation backend being investigated.

The long-term goal is to develop a mature compiler, package ecosystem, standard library and development toolchain.

### Planned Components

| Component | Purpose |
|---|---|
| VRYON Compiler | Compile VRYON source code. |
| VPM | Manage packages and dependencies. |
| Standard Library | Provide essential built-in functionality. |
| Native Packages | Extend language capabilities. |
| Local Libraries | Provide reusable functionality. |
| Language Server | Editor integration and diagnostics. |
| Formatter | Consistent source formatting. |

## Contributing

Contributions are welcome as the project develops.

Areas of potential contribution include:

- Compiler development.
- Native package development.
- Local library development.
- Syntax and language design.
- Documentation.
- Testing and benchmarking.

Please discuss significant language or compiler changes before submitting major contributions.

## Project Status

 VRYON is a work in progress.

Features, syntax and architecture are subject to change as development continues. Proposed functionality should not be considered implemented until it is documented and available in the compiler.

---

**VRYON — Versatile Runtime and Yield-Oriented Notation.**