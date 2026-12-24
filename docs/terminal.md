# Tropical 0.3 terminal previews

Ratatui TestBackend at 104 × 24 with synthetic sessions. Plain text omits terminal colors. Regenerate with `UPDATE_TROPICAL_SNAPSHOTS=1 cargo test -p tropical-tui snapshots`.

## Workspace

```text

  T R O P I C A L   /   Auto   no active provider   Idle

          __   __            WORKSPACE
      _.-'  \ /  '-._        ~/work/helpers
    .'__  .-\Y/-.  __'.
     / .-' / | \ '-. \       PROVIDERS
    /_/   /_/ \_\   \_\      claude enabled  codex enabled  antigravity off  qwen enabled
         (▰▰━▰▰)             Codex · balance unknown
          \ u /
           / /               RECENT SESSIONS
          | |                0d96d4ac  complete    Check the bounds
           \ \               17c12256  waiting     Implement double(n)
      ~-.____|____.-~




  Local session  /  /help   tools folded

   > Ask a question or type /help

  Enter send   Tab complete   Ctrl-P models   Ctrl-R sessions   Ctrl-J newline   /help

```

## Provider and model

```text

  T R O P I C A L   /   Auto   no active provider   Idle

  Provider and model    / ▏   5 matches

      claude        ·  enabled    ·  native default
      codex         ·  enabled    ·  native default
   ›  codex         ·  enabled    ·  example-model
      antigravity   ·  off        ·  native default
      qwen          ·  cooldown   ·  native default








  Local session  /  /help   tools folded

   > Ask a question or type /help

  Type to filter   ↑ ↓ move   Enter select   Esc close

```

## Session history

```text

  T R O P I C A L   /   Auto   no active provider   Idle

  Session history    / ▏   2 matches

   ›  0d96d4ac  complete    Check the bounds
      17c12256  waiting     Implement double(n)











  Local session  /  /help   tools folded

   > Ask a question or type /help

  Type to filter   ↑ ↓ move   Enter select   Esc close

```

## Active generation

```text

  T R O P I C A L   /   Auto   claude   Working

      _\|/_      > Explain how to clamp a value
     / /|\ \     @ provider · claude
     (▰▰━▰▰) ..  Bounds
      \ u /      Start with a lower bound and apply min last.
   ~-.__|__.-~   ```python
                 def clamp(x, low, high):
                     return min(high, max(low, x))
                 ```







  Token counts unknown   tools folded

   > Ask a question or type /help

  Esc cancel   PgUp/Dn scroll   Ctrl-T tools   Ctrl-End follow

```

## Automatic failover

```text

  T R O P I C A L   /   Auto   qwen · qwen4-max   Switching

      _\|/_      > Implement double(n)
     / /|\ \     @ provider · qwen
     (▰▰━▰▰) >>  ! Weekly limit · reset unknown · provider on cooldown
      \ v /      @ Checkpoint saved
   ~-.__|__.-~










  Tokens 0 in · 0 out   tools folded

   > Ask a question or type /help

  Esc cancel   PgUp/Dn scroll   Ctrl-T tools   Ctrl-End follow

```
