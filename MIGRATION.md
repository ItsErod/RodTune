# Moving from FPSTune v2.x to v3.0.1

v3 is a desktop app with its own window. Existing users do not download anything again.

1. Leave the v2 tray app running, or start it once if it is closed.
2. v2 checks the latest GitHub release, downloads `FPSTune.exe`, verifies the hash, and restarts.
3. v3 reads the same Local AppData folder, so history, the saved name, and undo backups stay put.
4. The old Run value is moved to FPSTune, and leftover `.exe.old` files are removed.
5. Open the tray icon to use the new window. Optimize is the first button.

Start with Windows stays as it was. Temperatures stay in C.
