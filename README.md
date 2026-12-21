This is a concept wayland compositor

What it is : a tiling/scrolling infinite wayland window compositor inspired by wayfire and mangowm,
designed to be stylish, extremely animated and configurable, my objective is to make it feel futuristic, lightweight in size, and beautiful, by still remaining customizable.

Unlike traditional window managers, Eolienne is configured in both Lua and CSS, traditional window managers only use one language, and saturn uses 2 interpreted languages.

Lua is used to configure the bindings, select animations of the window manager, and more , it looks like this.
Lua

```lua
-- Eolienne example config

local terminal = "alacritty"
local launcher = "rofi -show drun"
local browser  = "zen-browser"

-- Helper to keep binding definitions declarative and readable
local function bind(keys, action, arg)
  return { keys = keys, action = action, arg = arg }
end

return {
  general = {
    layout_mode       = "scrolling", -- "scrolling" | "tiling" | "hybrid"
    default_col_width = 0.5,         -- 50% of viewport width
    preset_widths     = { 0.33, 0.5, 0.75, 1.0 },
    focus_follows_mouse = true,
    cursor_warp       = true,
  },

  input = {
    keyboard = {
      layout  = "fr",
      variant = "",
      repeat_rate  = 40,
      repeat_delay = 250,
    },
    touchpad = {
      natural_scroll = true,
      tap_to_click   = true,
      drag_lock      = false,
    },
  },

  animations = {
    enabled = true,
    presets = {
      window_open  = "Fade",
      window_close = "Explode",
      strip_scroll = "g",
      focus_shift  = "snap-glow",
      workspace    = "Photo Cube",
    },
  },

  -- Keybindings (Super = Mod4)
  bindings = {
    -- Applications
    bind("super + return",       "spawn", terminal),
    bind("ctrl + alt + t",       "spawn", terminal),
    bind("super + d",            "spawn", launcher),
    bind("super + b",            "spawn", browser),

    -- Window Management
    bind("super + q",            "close_focused"),
    bind("super + f",            "toggle_fullscreen"),
    bind("super + space",        "toggle_floating"),
    bind("super + r",            "cycle_column_width"),

    -- Infinite Strip Navigation
    bind("super + left",         "focus_column", "prev"),
    bind("super + right",        "focus_column", "next"),
    bind("super + up",           "focus_window", "up"),
    bind("super + down",         "focus_window", "down"),

    -- Manipulate Strip Geometry
    bind("super + shift + left",  "move_column", "left"),
    bind("super + shift + right", "move_column", "right"),
    bind("super + ctrl + left",   "consume_into_column"),
    bind("super + ctrl + right",  "expel_from_column"),

    -- System & Reload
    bind("super + shift + r",     "reload_config"),
    bind("super + shift + e",     "exit_compositor"),
  },

  -- Window Rules (matched against app_id or title, injects CSS classes)
  rules = {
    { match = { app_id = "pavucontrol" }, floating = true, class = "utility-modal" },
    { match = { app_id = "zen-browser" }, default_width = 0.75 },
    { match = { title  = "Picture-in-Picture" }, floating = true, sticky = true, class = "pip-overlay" },
  },

  autostart = {
    "waybar",
    "mako",
  },
}
```
CSS is used to configure the style of the window manager. The animation speed the outline of the borders, the style of the borders, the roundness of the window borders, the colors of active and inactive windows, their transparency, etc
CSS

```css

/* example CSS for Eolienne */

:root {
  --bg-void:        #000000;
  --accent-primary: #0a00ff;
  --accent-glow:    rgba(10, 0, 255, 0.55);
  --border-dim:     #1a1a2e;
  --text-hud:       #e0e6ff;

  /* Custom compositor timing functions */
  --ease-orbital:   cubic-bezier(0.16, 1, 0.3, 1);
  --ease-snap:      cubic-bezier(0.2, 0.9, 0.25, 1);
}

/* Global viewport & infinite strip container */
compositor {
  background-color: var(--bg-void);
  font-family: "Oxanium", monospace;

  /* Strip scrolling & camera pan physics */
  --saturn-scroll-duration: 280ms;
  --saturn-scroll-easing: var(--ease-orbital);
  --saturn-gap: 10px;
  --saturn-edge-padding: 16px;
}

/* Base window surface */
window {
  border-radius: 0px;
  border-width: 2px;
  border-style: solid;
  border-color: var(--border-dim);
  background-color: rgba(0, 0, 0, 0.85);
  opacity: 0.88;

  /* Glassmorphism & shader effects */
  backdrop-filter: blur(12px) saturate(120%);
  box-shadow: 0 8px 24px rgba(0, 0, 0, 0.7);

  /* Smooth state interpolation when focus or geometry changes */
  transition:
    border-color 180ms var(--ease-snap),
    opacity      200ms ease-out,
    box-shadow   220ms var(--ease-snap),
    transform    260ms var(--ease-orbital);
}

/* Active / focused window */
window:focus {
  border-color: var(--accent-primary);
  opacity: 1.0;
  box-shadow:
    0 0 18px var(--accent-glow),
    inset 0 0 4px var(--accent-glow);
}

/* Floating windows & modals */
window.floating {
  border-width: 2px;
  border-style: double;
  border-color: #3b33ff;
  box-shadow: 0 16px 40px rgba(0, 0, 0, 0.9);
}

/* Custom class injected via init.lua rules */
window.pip-overlay {
  border-color: #00f0ff;
  opacity: 0.95;
}

/* Fullscreen override */
window:fullscreen {
  border-width: 0px;
  box-shadow: none;
}

/* Keyframe definitions referenced by init.lua animation presets */
@keyframes iris-expand {
  0% {
    opacity: 0;
    transform: scale(0.92);
  }
  100% {
    opacity: 1;
    transform: scale(1);
  }
}

@keyframes crt-collapse {
  0% {
    opacity: 1;
    transform: scale(1, 1);
  }
  60% {
    opacity: 0.8;
    transform: scale(1.02, 0.03);
  }
  100% {
    opacity: 0;
    transform: scale(0, 0);
  }
}

/* HUD overlay for workspace/strip overview */
overview-hud {
  background-color: rgba(0, 0, 0, 0.78);
  backdrop-filter: blur(18px);
  border-top: 1px solid var(--accent-primary);
  color: var(--text-hud);
  --saturn-overview-scale: 0.65;
}
```

These 2 config files allow the user to share their wm dotfiles easily without changing their main config and binds, unlike most vms
Animations

Animations will have various styles,
workspace switching animations

(sources of inspiration of these animations are taken from https://www.3dgifmaker.com/ or capcut)
ain :

 - 360 spin

 - front flip

 - Photo Cube

 - Shockwave

 - Five by five

 -  Scrolling (top)

 -  scrolling (side)

window animations, also taken from https://www.3dgifmaker.com/, or from the capcut text editor
closed or exit

 - Explode

 - Fade out

 - slide

 - panel flip out

 - grid out

 - glitch out

opened windows

 - cross open

 - fade in

 - splice in

 - grid in (like in portal 2)

 - glitch in

window / workspace overview animations
overview animations

 - normal overview (default)

 - Polaroid focus (like camera pictures)

 - ps4 (playstation 4 menu style)

 - winaero (windows 7 / vista workspace view)

 - carousel

 - wheel (windows spin as you overview them until you select one)

Animations can be randomized for each action like this :
```lua

animations = {
  enabled = true,
  presets = {
    -- Pass a table of animations to pick one at random on every trigger
    window_open  = { "cross open", "fade in", "splice in", "grid in", "glitch in" },
    window_close = { "Explode", "Fade out", "panel flip out", "grid out", "glitch out" },
    workspace    = { "360 spin", "front flip", "Photo Cube", "Shockwave", "Five by five" },
    overview     = { "Polaroid focus", "ps4", "winaero", "carousel", "wheel" },
  },
}
```

but can also be shuffled, shuffle has 2 modes, randomized and playlist :

randomize : randomizes an animation declared in shuffle in a specific playlist
playlist : plays the animations in order, in a loop, like this :

```lua
animations = {
  enabled = true,
  shuffle = true,
  shuffle_mode = "randomize"
  shuffle_openwindows = {"fade in", "grid in"},
  shuffle_overview= {"ps4", "winaero", "wheel", "Photo Cube"},
  shuffle_closedwindows = {"Explode", "glitch out"},
  shuffle_workspace = {"Photo Cube", "Five by Five"},
  presets = {
    -- Pass a table of animations to pick one at random on every trigger
    window_open  = { "shuffle" },
    window_close = { "shuffle" },
    workspace    = { "shuffle" },
    overview     = { "shuffle" },
  },
}
```

This will shuffle between animations like a playlist / randomized

You can also play a specific animation for a specific action with a bind, for example, ctrl + alt + t opens overview as winaero, and ctrl + t opens overview in carousel

# window rules

your windows can be more unique and stand out from each other with window rules, if you want a specific window to do a specific animation on open or close, have a specific opacity or behavior, it's there, window rules can also override specific window manager rules, and it looks like this :

```lua

windowrules = {
  -- window rule for alacritty
  ["alacritty"] = {
  animations = {
    enabled = true,
    shuffle = true,
    shuffle_closedwindows = {"glitch out", "Explode"},
    window_open = {"Fade in"},
    window_close = {"shuffle"}
   }
  }

    -- window rule for discord
  ["discord"] = {
  animations = {
    enabled = true,
    shuffle = false,
    window_open = {"Fade in"},
    window_close = {"Explode"}
   }
  }
  
    -- window rule for firefox
  ["discord"] = {
  animations = {
    enabled = false,
   }
  }
}
```

Window rules are also possible in CSS 

```css
/* Window rules for opacity, borders & animation speed (matched by app_id / CSS class) */
window[app-id="alacritty"] {
  opacity: 0.88;
  border-radius: 0px;
  border-width: 2px;
  border-style: solid;
  border-color: #1a1a2e;
  animation-speed: 1.0;
}

window[app-id="alacritty"]:focus {
  opacity: 0.96;
  border-width: 2px;
  border-style: solid;
  border-color: #0a00ff;
}

window[app-id="discord"] {
  opacity: 0.9;
  border-radius: 0px;
  border-width: 2px;
  border-style: solid;
  border-color: #3b33ff;
  animation-speed: 0.85;
}

window[app-id="zen-browser"] {
  opacity: 1;
  border-radius: 0px;
  border-width: 1px;
  border-style: solid;
  border-color: #1a1a2e;
  animation-speed: 1.0;
}

window.utility-modal {
  opacity: 0.92;
  border-radius: 0px;
  border-width: 2px;
  border-style: double;
  border-color: #3b33ff;
  animation-speed: 1.25;
}

window.pip-overlay {
  opacity: 0.95;
  border-radius: 0px;
  border-width: 2px;
  border-style: solid;
  border-color: #00f0ff;
  animation-speed: 1.1;
}
```
 
But CSS is only used for window opacity and border colors.

Note : if any window rule isn't specified, the window will automatically go to the defaults of the window manager; this means that if you declare anything inside a window rule, or only specific things, it'll keep the defaults. 
  
# planned features

these are the features that the wm offers :

    overlapping binds (using 2 of the same binds to execute a command will not report a conflict, instead it'll execute both)

    infinite canvas (never run out of workspaces, a bit like hyprland does it)

    overview (look at all your workspace window with a single bind)

    animations

Architecture

    Smithay instead of wlroots as the wayland library

    Written in Rust for memory safety and maturity

tree

project tree :
```
Eolienne/
├── Cargo.toml
├── Cargo.lock
├── resources/
│   └── shaders/                  # GLSL / WGSL shaders for custom compositor effects
│       ├── window.frag           # Borders, blur/opacity, active glow, and CSS hooks
│       ├── photo_cube.vert       # 3D workspace cube rotation & perspective projection
│       ├── photo_cube.frag
│       ├── explode.vert          # Per-quad/shard displacement for "Explode"
│       ├── explode.frag
│       ├── shockwave.frag        # Radial distortion wave on workspace switch
│       └── spiral_vanish.frag    # Vortex/spiral dissolve shader
├── examples/
│   ├── init.lua                  # Example Lua config (bindings, rules, animations)
│   └── style.css                 # Example CSS styling (sharp 0px borders, easing, HUD)
└── src/
    ├── main.rs                   # Entry point, CLI args, signal/event loop bootstrap
    ├── state.rs                  # Global compositor state (workspaces, strip, focus, rules)
    ├── backend/
    │   ├── mod.rs
    │   ├── udev_drm.rs           # Bare-metal DRM/KMS + libinput session backend
    │   └── winit.rs              # Nested window backend for fast dev/testing
    ├── wayland/
    │   ├── mod.rs
    │   ├── compositor.rs         # wl_compositor, subsurfaces, buffer/damage handling
    │   ├── xdg_shell.rs          # Toplevels, popups, window metadata (app_id, title)
    │   ├── seat.rs               # Keyboard, pointer, touchpad, repeat & focus routing
    │   └── output.rs             # Multi-monitor modes, scaling, refresh/vblank pacing
    ├── layout/
    │   ├── mod.rs
    │   ├── strip.rs              # Infinite horizontal strip, column widths, consume/expel
    │   ├── tiling.rs             # Tiling / hybrid column & floating window placement
    │   ├── workspace.rs          # Infinite/dynamic workspace slots & active tracking
    │   └── overview.rs           # Overview grid/strip projection & hit-testing
    ├── config/
    │   ├── mod.rs
    │   ├── lua.rs                # `mlua` loader, hot-reload, multi-bind action list
    │   ├── css.rs                # CSS parser & cascade resolver (classes, states, vars)
    │   └── rules.rs              # Window rule matcher (`app_id`, `title`) -> CSS classes
    ├── render/
    │   ├── mod.rs
    │   ├── renderer.rs           # Smithay / GLES / wgpu frame submission & damage sync
    │   ├── shaders.rs            # Shader compilation, uniforms, and pass management
    │   └── hud.rs                # Overview HUD & status overlay rendering
    └── animations/
        ├── mod.rs
        ├── timeline.rs           # Frame-driven progress, cubic-bezier easing curves
        ├── workspace_fx.rs       # 360 Spin, Front Flip, Photo Cube, Shockwave, 5x5, Scroll
        └── window_fx.rs          # Fade, Explode, Spiral & Vanish, snap-glow transitions
```
        
This is everything needed for the project.

# Contribution guidelines

Everyone is welcome to contribute to the code except people infected with ai psychosis
no this does not mean AI is completely forbidden from the project, otherwise I'd be a huge hypocrite because I use AI to assit me with code myself 
However, if you contribute (even with AI) , you MUST :

- KNOW WHAT THE CODE YOU'RE IMPLEMENTING DOES
- MAKE SURE IT WORKS
- NOT IMPLEMENT EVERYTHING WITH AI

If I suspect code being AI-generated, I will then ask you what the code does, or refuse the PR.
If you implement new animations with AI I don't really care, just make sure you don't break the compositor when implementing it

IF AI OR YOU MAKES A BUG, YOU ARE RESPONSIBLE FOR IT.

# AI usage

The core design, idea, and most backend code is written by me from scratch with no AI-agent implementations.
However I can't animate, and I'll be honest on the fact I asked TIM SWEENY (AI) to implement the animations I wanted in there.
No worries though, I know what the code does and how to maintain it.
And before pushing any change, I'll always make sure everything works fine.
If you experience issues, feel free to report them anytime.
