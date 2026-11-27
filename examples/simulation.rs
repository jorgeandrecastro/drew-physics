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

//! Example of real-time integration and simulation with `drew_physics`.
//!
//! This program demonstrates creating a bounded 2D physics world (240x320),
//! interactions between bodies (body-to-body collisions), bouncing off
//! boundaries, and dynamically removing a body during the simulation.
//!
//! Run with:
//! ```sh
//! cargo run --example simulation
//! ```

use drew_physics::{Body, Vec2, World, WorldSettings};

/// The main entry point for the example program.
fn main() {
    println!("=== drew-physics simulation demo (v0.2.0) ===");

    // Configure the world settings (240x320 screen)
    let settings = WorldSettings {
        gravity: Vec2::new(0.0, 9.81),
        viscosity: 0.02,
        bounds_min: Vec2::ZERO,
        bounds_max: Vec2::new(240.0, 320.0),
    };

    // Create a physics world with a fixed capacity of 4 bodies
    let mut world = World::<4>::new(settings);

    // 1. Add the first dynamic ball
    let mut ball_one = Body::new(Vec2::new(100.0, 50.0), 1.0, 10.0);
    ball_one.velocity = Vec2::new(30.0, 10.0);
    let idx1 = world.add_body(ball_one).expect("World is full");

    // 2. Add a second ball in its path to trigger a collision
    let mut ball_two = Body::new(Vec2::new(160.0, 55.0), 1.5, 12.0);
    ball_two.velocity = Vec2::new(-20.0, 5.0);
    let _idx2 = world.add_body(ball_two).expect("World is full");

    // Time interval per frame (~60 frames per second)
    let dt = 0.016;

    // Run the simulation for 60 time steps
    for step in 0..60 {
        world.step(dt);

        // Demonstrate dynamic removal halfway through the simulation (at frame 30)
        if step == 30 {
            println!("> Removing the first body via remove_body({idx1})");
            world.remove_body(idx1);
        }

        // Display the first body's state if it still exists
        if let Some(body) = world.bodies[idx1] {
            let x_px = body.position.x as i32;
            let y_px = body.position.y as i32;

            if step % 10 == 0 {
                println!(
                    "Frame {:02} | Ball 1 Pos: ({:3}, {:3}) | Vel: ({:6.2}, {:6.2})",
                    step, x_px, y_px, body.velocity.x, body.velocity.y
                );
            }
        } else if step >= 30 && step % 10 == 0 {
            println!("Frame {:02} | Ball 1 has been removed from the world.", step);
        }
    }
}
