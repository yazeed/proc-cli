# proc demo: a busy process, what started it, what else is running, and stopping them.
# Rendered in Docker so no real machine's processes appear; see demo.Dockerfile
# for the two commands. Paths are relative to the repo root, mounted at /vhs.

Output demo.gif
Output docs/assets/demo.mp4

Set Shell "bash"
Set FontFamily "JetBrainsMono Nerd Font"
Set FontSize 18
Set LineHeight 1.25
Set Width 1100
Set Height 760
Set Padding 26
Set Margin 22
Set MarginFill "#11111b"
Set WindowBar Colorful
Set WindowBarSize 36
Set BorderRadius 12
Set Theme "Catppuccin Mocha"
Set TypingSpeed 45ms

# Off camera: demo/init started a file watcher that is stuck in a loop. Here,
# a dev server goes into an old tmux session and a preview server into the
# background, then both are forgotten.
Hide
Type "source ~/.bashrc && cd ~/code/shop && tmux new-session -d -s old 'npm run dev' && (setsid node preview.js >/dev/null 2>&1 </dev/null &) && sleep 1 && clear"
Enter
Sleep 2s
Show

# Scene 1: something is busy
Type@20ms "# Something is using the CPU. What is it?"
Enter
Type "proc list --limit 5"
Enter
Sleep 3.5s

# Scene 2: where it came from. demo/init starts the watcher first, so it is PID 8
# on every run; if the container's start changes, check it with `ps` and update.
Hide
Type "clear"
Enter
Show
Type@20ms "# A watcher from this project. What started it?"
Enter
Type "proc why 8"
Enter
Sleep 4s

# Scene 3: what else is still running from here
Hide
Type "clear"
Enter
Show
Type@20ms "# Its terminal is gone. What else is still running from this project?"
Enter
Type "proc in ."
Enter
Sleep 4s
Type@20ms "# The same facts as JSON, for scripts and AI agents:"
Enter
Type "proc in . --json | jq -c '.processes[] | {pid, name, cwd}'"
Enter
Sleep 4s

# Scene 4: stop them, seeing the list first
Hide
Type "clear"
Enter
Show
Type@20ms "# Stop this project's node processes, seeing the list first:"
Enter
Type "proc kill node --in ."
Enter
Sleep 2s
Type "y"
Sleep 2.5s
Type@20ms "# The old dev server is gone, so a new one starts:"
Enter
Type "npm run dev"
Enter
Sleep 3s
Ctrl+C
Sleep 1s

# Scene 5: where to get it
Hide
Type "clear"
Enter
Show
Type@20ms "# Get proc: brew install yazeed/proc/proc  or  proc-cli.com"
Sleep 4.5s
