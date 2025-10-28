# Tauri Overlay Example (Windows)

A minimal, production-friendly example of creating a **HUD-style overlay** with [Tauri](https://tauri.app).  
This overlay is:

- Always on top (even when clicking around)
- Click-through (doesn't steal focus)
- Pinned to the bottom-right corner
- Styled with Tailwind

This is meant as a **reference / boilerplate** for anyone who wants a clean overlay for achievements, stats, FPS counters, etc...

---

## Preview

![Image of the overlay example](screenshots/showcase.png)

---

## How It Works

This overlay behaves like a lightweight HUD. It remains visible while the user interacts with other applications, without ever taking focus or interfering with the operating system. The window ignores mouse input, allowing users to interact with applications beneath it without the overlay moving or losing its position (except taskbar due to the default high z-profile).

## Known Limitations

- The overlay works fine in borderless or windowed fullscreen modes, but not in true fullscreen-exclusive mode.
- Fullscreen-exclusive rendering typically places the game surface above all normal topmost windows. Supporting this properly would require additional OS-level techniques (such as layered windows, OBS-style injection, or GPU/API hooking).
- If you manage to implement a reliable solution for fullscreen-exclusive support, consider opening a pull request and include:
  - which platform(s) your change targets (Windows/Linux/macOS),
  - a short explanation of the method used (APIs or hooks involved),
  - any new runtime or build dependencies,
  - any relevant security or stability notes,
  - a small example or test case showing the overlay working over a fullscreen-exclusive application.

# Using it as a DLL

If you want to integrate this overlay into another application as a dynamic library rather than a standalone executable, you can refer to the official Tauri example:

https://github.com/tauri-apps/tauri/tree/1.x/examples/tauri-dynamic-lib

Be aware that this example targets Tauri v1 and may not fully match the current v2 structure. If you choose to follow it, you will likely need to make adjustments for Tauri v2. This guide is still a very good reference point.
