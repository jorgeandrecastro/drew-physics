# drew-physics

[![Crates.io](https://img.shields.io/crates/v/drew-physics.svg)](https://crates.io/crates/drew-physics)
[![Downloads](https://img.shields.io/crates/d/drew-physics.svg)](https://crates.io/crates/drew-physics)
[![docs.rs](https://docs.rs/drew-physics/badge.svg)](https://docs.rs/drew-physics)
[![License](https://img.shields.io/crates/l/drew-physics.svg)](LICENSE)

A generic, deterministic, allocation-free 2D physics simulation engine optimized for `f32`, designed for resource-constrained and embedded environments (`#![no_std]`).

## The Engine's Four Pillars

| Component | Role | Features |
|---|---|---|
| **Static storage** | Stores bodies without heap allocation | Uses a generic fixed-size array `[Option<Body>; N]` with dynamic addition and removal |
| **Numerical integration** | Calculates velocity and position trajectories | Semi-implicit Euler for improved dynamic stability |
| **Collision handling** | Detects and resolves collisions | Impulse-based bouncing at boundaries and between bodies (circle-circle) |
| **Environmental forces** | Applies global constraints | Supports gravity and viscosity (medium drag) |

## Install

Add this to your `Cargo.toml`:

```toml
[dependencies]
drew-physics = "0.2"
```

There are no external dependencies other than an embedded square-root math library. This library is compatible with all `#![no_std]` targets.

## Usage
### Initialization and simulation loop
```rust
use drew_physics::{Body, Vec2, World, WorldSettings};

// Configure the environment
let settings = WorldSettings {
    gravity: Vec2::new(0.0, 9.81),
    viscosity: 0.05,
    bounds_min: Vec2::ZERO,
    bounds_max: Vec2::new(800.0, 600.0),
};

// Create a world with a maximum capacity of 10 bodies
let mut world = World::<10>::new(settings);

// Add a dynamic body (mass = 1.0, radius = 5.0)
let mut body = Body::new(Vec2::new(100.0, 100.0), 1.0, 5.0);
body.velocity = Vec2::new(50.0, 0.0);

let body_idx = world.add_body(body).expect("World capacity reached");

// Advance the simulation by one time step (dt = 16 ms)
world.step(0.016);

// Optionally remove the body by its index
world.remove_body(body_idx);
```

## Static Bodies and Applied Forces

To create a static body (immobile and unaffected by gravity), set its mass to `0.0`:
```rust
use drew_physics::{Body, Vec2};

// A stationary body with a radius of 10.0
let static_body = Body::new(Vec2::new(400.0, 300.0), 0.0, 10.0);

// You can also apply instantaneous forces to a dynamic body
let mut dynamic_body = Body::new(Vec2::new(100.0, 100.0), 2.0, 5.0);
dynamic_body.apply_force(Vec2::new(10.0, -50.0));
```

## Complete Examples

Run the command-line demo:
```bash
cargo run --example simulation
```
Visual demo using Bevy 0.19:

```bash
cargo run --example simulation_gui
```


## Changelog

    0.2.0: Added body-to-body collisions (circle-circle), the `remove_body` method for dynamic removal, and fixed gravity application.
    0.1.0: Initial release: `#![no_std]` support, semi-implicit Euler integration, viscous drag, box boundaries, and support for static and dynamic bodies.

## 🛡️ License

Licensed under either of:

    MIT license (http://opensource.org/licenses/MIT)

    Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0)

at your option.

## 🦅 About

Developed by Jorge Andre Castro.