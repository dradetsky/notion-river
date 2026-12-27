# notion-river Release Notes

## Summary

Keep tab bars and Waybar out of view until their reveal modifier is held.

## Upgrading

Requires River 0.4.7 or later (XKB bindings protocol v3).

## New Features

Set `general.reveal_modifier` in `config.toml` (default: `super`). For Waybar,
configure `start_hidden`, `on-sigusr1: show`, and `on-sigusr2: hide`; see the
README and shipped Waybar example.

## Bug Fixes

No additional bug fixes.
