# Ariadne Camera Control

A basic Rust prototype for the camera control system of **Project Ariadne**, an autonomous post-earthquake exploration and rescue robot.

## Overview

This program provides a simple command-line interface for controlling the camera's logical **pan** and **tilt** position.

The camera starts at the center position:

```text
(0, 0)
```

The first coordinate represents **pan**, while the second represents **tilt**.

## Controls

| Input | Action        |
| ----- | ------------- |
| 1     | Pan Left      |
| 2     | Pan Right     |
| 3     | Center Camera |
| 4     | Tilt Up       |
| 5     | Tilt Down     |
| 6     | End Program   |

## Position System

```text
                 Tilt (+)
                    ↑
                    |
          Pan (-) ← (0,0) → Pan (+)
                    |
                    ↓
                 Tilt (-)
```

The program uses `f64` values for the pan and tilt coordinates, allowing fractional movement such as `0.5` (after the code has been edited t support such inputs).

For example:

```text
(0,0) → (0.5,0) → (1.0,0)
```

## Current Functionality

* Receives user commands through terminal input.
* Processes commands using Rust `match`.
* Tracks the camera's pan and tilt position.
* Allows the camera to be returned to `(0,0)`.
* Displays the updated position after each command.
* Handles invalid inputs.
* Allows the program to be safely terminated.

## Hardware Integration

This is currently a **software-level prototype**.

The program does not directly control physical servos or motors. The logical pan/tilt commands are intended to provide an interface that can later be connected to the camera's hardware control system by the CS/EE team.

A future implementation can map the software coordinates to the appropriate servo angles, PWM signals, or communication protocol.

## Technology

* **Language:** Rust
* **Interface:** Command-line
* **Project Type:** Software prototype

## Project

This software component is part of **Project Ariadne**, a post-earthquake exploration and rescue robot designed to navigate collapsed structures and assist in locating potential survivors.
