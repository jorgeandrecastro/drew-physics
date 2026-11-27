// Copyright (C) 2026 Jorge Andre Castro
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU General Public License as published by
// the Free Software Foundation, either version 2 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU General Public License for more details.

#![no_std]
#![deny(missing_docs)]
#![forbid(unsafe_code)]

//! # `no_std` 2D Physics Engine
//!
//! A minimal, deterministic 2D physics simulation engine designed for
//! resource-constrained and embedded environments without dynamic allocation (`#![no_std]`).
//!
//! ## Features
//!
//! - **Allocation-free (`no_std`)**: Uses generic fixed-size arrays `[Option<Body>; N]`.
//! - **Semi-implicit Euler integration**: Provides good numerical stability for velocity and position.
//! - **Boundary and collision handling**: Automatically detects and resolves collisions with boundaries and between bodies (circle-circle) using impulses.
//! - **Viscosity and gravity**: Supports global environmental forces.
//! - **Lifecycle management**: Dynamically adds and removes bodies within the capacity of the static array.
//!
//! ## Usage Example
//!
//! ```ignore
//! use drew_physics::{Body, Vec2, World, WorldSettings};
//!
//! // Configure the environment
//! let settings = WorldSettings {
//!     gravity: Vec2::new(0.0, 9.81),
//!     viscosity: 0.1,
//!     bounds_min: Vec2::ZERO,
//!     bounds_max: Vec2::new(800.0, 600.0),
//! };
//!
//! // Create a world that can hold up to 10 bodies
//! let mut world = World::<10>::new(settings);
//!
//! // Create a dynamic body (mass = 2.0, radius = 5.0)
//! let body = Body::new(Vec2::new(100.0, 100.0), 2.0, 5.0);
//! let body_idx = world.add_body(body).expect("World is full");
//!
//! // Simulate one time step (dt = 16 ms)
//! world.step(0.016);
//! ```

use core::ops::{Add, AddAssign, Mul, Sub};

/// A 2D vector with floating-point (`f32`) components.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec2 {
    /// Component on the horizontal X axis.
    pub x: f32,
    /// Component on the vertical Y axis.
    pub y: f32,
}

impl Vec2 {
    /// The zero vector `(0.0, 0.0)`.
    pub const ZERO: Self = Self { x: 0.0, y: 0.0 };

    /// Creates a new 2D vector with the given `x` and `y` components.
    pub const fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }

    /// Calculates the squared magnitude of the vector (x² + y²).
    ///
    /// Useful for comparing distances without the cost of calculating a square root (`sqrt`).
    pub fn length_squared(&self) -> f32 {
        self.x * self.x + self.y * self.y
    }
}

impl Add for Vec2 {
    type Output = Self;
    fn add(self, rhs: Self) -> Self {
        Self {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
        }
    }
}

impl AddAssign for Vec2 {
    fn add_assign(&mut self, rhs: Self) {
        self.x += rhs.x;
        self.y += rhs.y;
    }
}

impl Sub for Vec2 {
    type Output = Self;
    fn sub(self, rhs: Self) -> Self {
        Self {
            x: self.x - rhs.x,
            y: self.y - rhs.y,
        }
    }
}

impl Mul<f32> for Vec2 {
    type Output = Self;
    fn mul(self, rhs: f32) -> Self {
        Self {
            x: self.x * rhs,
            y: self.y * rhs,
        }
    }
}

/// A particle-like physical body in the simulation.
#[derive(Clone, Copy, Debug)]
pub struct Body {
    /// The body's current position in 2D space.
    pub position: Vec2,
    /// The linear velocity vector.
    pub velocity: Vec2,
    /// Acceleration accumulated during the current time step.
    pub acceleration: Vec2,
    /// Inverse mass (1 / m). A value of `0.0` indicates infinite mass (a static/stationary body).
    pub inv_mass: f32,
    /// Coefficient of restitution/bounce (from `0.0` for a perfectly inelastic collision to `1.0` for a perfectly elastic collision).
    pub restitution: f32,
    /// The body's radius (used to detect collisions with the world boundaries).
    pub radius: f32,
}

impl Body {
    /// Creates a new physical body at the given position.
    ///
    /// If `mass <= 0.0`, the inverse mass (`inv_mass`) is set to `0.0`,
    /// making the body static (unaffected by gravity and forces).
    pub fn new(position: Vec2, mass: f32, radius: f32) -> Self {
        let inv_mass = if mass <= 0.0 { 0.0 } else { 1.0 / mass };
        Self {
            position,
            velocity: Vec2::ZERO,
            acceleration: Vec2::ZERO,
            inv_mass,
            restitution: 0.8,
            radius,
        }
    }

    /// Returns whether the body is static (infinite mass / `inv_mass == 0.0`).
    pub fn is_static(&self) -> bool {
        self.inv_mass == 0.0
    }

    /// Applies an external force to the body.
    ///
    /// Has no effect if the body is static (`inv_mass == 0.0`).
    pub fn apply_force(&mut self, force: Vec2) {
        if self.inv_mass > 0.0 {
            self.acceleration += force * self.inv_mass;
        }
    }
}

/// Global physical environment settings.
#[derive(Clone, Copy, Debug)]
pub struct WorldSettings {
    /// Gravitational acceleration vector (e.g. `Vec2::new(0.0, 9.81)`).
    pub gravity: Vec2,
    /// Medium friction/viscosity coefficient that creates drag on moving bodies.
    pub viscosity: f32,
    /// Top-left corner (minimum coordinates) of the bounding box.
    pub bounds_min: Vec2,
    /// Bottom-right corner (maximum coordinates) of the bounding box.
    pub bounds_max: Vec2,
}

/// A physics world that manages integration and the overall simulation.
///
/// Stores a set of bodies in a static array of size `N`, avoiding heap allocation.
pub struct World<const N: usize> {
    /// Slots reserved for the world's physical bodies.
    pub bodies: [Option<Body>; N],
    /// Global physics world settings.
    pub settings: WorldSettings,
}

impl<const N: usize> World<N> {
    /// Creates a new physics world with the specified settings.
    pub fn new(settings: WorldSettings) -> Self {
        Self {
            bodies: [None; N],
            settings,
        }
    }

    /// Returns a mutable iterator over the world's bodies.
    pub fn bodies_mut(&mut self) -> &mut [Option<Body>; N] {
        &mut self.bodies
    }

    /// Adds a body to the first available slot in the world.
    ///
    /// Returns `Some(index)` on success, or `None` if the maximum capacity `N` has been reached.
    pub fn add_body(&mut self, body: Body) -> Option<usize> {
        for (idx, slot) in self.bodies.iter_mut().enumerate() {
            if slot.is_none() {
                *slot = Some(body);
                return Some(idx);
            }
        }
        None
    }

    /// Advances the simulation by a time interval `dt` (in seconds).
    ///
    /// Applies gravity, performs semi-implicit Euler integration, applies
    /// medium viscosity, and resolves collisions with the world boundaries.
    pub fn step(&mut self, dt: f32) {
        for slot in self.bodies.iter_mut() {
            if let Some(body) = slot {
                if body.is_static() {
                    continue;
                }

                // 1. Accumulate gravity (which is an acceleration)
                body.acceleration += self.settings.gravity;

                // 2. Semi-implicit Euler integration
                body.velocity += body.acceleration * dt;

                // 3. Apply medium viscosity
                if self.settings.viscosity > 0.0 {
                    let damping = (1.0 - self.settings.viscosity * dt).max(0.0);
                    body.velocity = body.velocity * damping;
                }

                // 4. Update the position
                body.position += body.velocity * dt;

                // 5. Reset the acceleration
                body.acceleration = Vec2::ZERO;

                // 6. Handle boundary collisions
                Self::resolve_boundaries(body, &self.settings);
            }
        }

        // Resolve collisions between bodies
        self.resolve_body_collisions();
    }

    /// Detects and resolves collisions between a body and the world boundaries.
    fn resolve_boundaries(body: &mut Body, settings: &WorldSettings) {
        let min_x = settings.bounds_min.x + body.radius;
        let max_x = settings.bounds_max.x - body.radius;
        let min_y = settings.bounds_min.y + body.radius;
        let max_y = settings.bounds_max.y - body.radius;

        if body.position.x < min_x {
            body.position.x = min_x;
            body.velocity.x = -body.velocity.x * body.restitution;
        } else if body.position.x > max_x {
            body.position.x = max_x;
            body.velocity.x = -body.velocity.x * body.restitution;
        }

        if body.position.y < min_y {
            body.position.y = min_y;
            body.velocity.y = -body.velocity.y * body.restitution;
        } else if body.position.y > max_y {
            body.position.y = max_y;
            body.velocity.y = -body.velocity.y * body.restitution;
        }
    }

    /// Removes a body from the world by its index.
    pub fn remove_body(&mut self, index: usize) {
        if index < N {
            self.bodies[index] = None;
        }
    }

    /// Resolves elastic collisions between all bodies in the world.
    fn resolve_body_collisions(&mut self) {
        for i in 0..N {
            for j in (i + 1)..N {
                // Ensure the indices differ and safely access both elements.
                if i == j {
                    continue;
                }

                // Safely access two distinct elements of a mutable array/slice in no_std.
                let (b1, b2) = if i < j {
                    let (left, right) = self.bodies.split_at_mut(j);
                    (&mut left[i], &mut right[0])
                } else {
                    let (left, right) = self.bodies.split_at_mut(i);
                    (&mut right[0], &mut left[j])
                };

                if let (Some(b1), Some(b2)) = (b1, b2) {
                    let normal = b2.position - b1.position;
                    let dist_sq = normal.length_squared();
                    let radius_sum = b1.radius + b2.radius;

                    if dist_sq < radius_sum * radius_sum && dist_sq > 0.0 {
                        // Use the embedded-f32-sqrt crate.
                        let dist = embedded_f32_sqrt::sqrt(dist_sq).unwrap_or(0.0);
                        if dist == 0.0 {
                            continue;
                        }

                        let normal = normal * (1.0 / dist);
                        let overlap = radius_sum - dist;

                        let total_inv_mass = b1.inv_mass + b2.inv_mass;
                        if total_inv_mass > 0.0 {
                            // Position correction
                            if !b1.is_static() {
                                b1.position += normal * (-overlap * (b1.inv_mass / total_inv_mass));
                            }
                            if !b2.is_static() {
                                b2.position += normal * (overlap * (b2.inv_mass / total_inv_mass));
                            }

                            // Impulse resolution
                            let rv = b2.velocity - b1.velocity;
                            let vel_along_normal = rv.x * normal.x + rv.y * normal.y;

                            if vel_along_normal < 0.0 {
                                let restitution = b1.restitution.min(b2.restitution);
                                let impulse_scalar =
                                    -(1.0 + restitution) * vel_along_normal / total_inv_mass;
                                let impulse = normal * impulse_scalar;

                                if !b1.is_static() {
                                    b1.velocity = b1.velocity - impulse * b1.inv_mass;
                                }
                                if !b2.is_static() {
                                    b2.velocity = b2.velocity + impulse * b2.inv_mass;
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
