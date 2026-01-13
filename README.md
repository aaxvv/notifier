# Notifier
A small rust CLI utility for showing message boxes or toast notifications on windows.  
I use this as part of small scripts or batch files to show feedback to the user.

Example Usage:
```
Show a message box with a single "Ok" button and an information icon
> .\notifier.exe message-box "Title" "Message box content" -b ok -i information

Show a toast notification from "My Application" with a title and 3 text lines
> .\notifier.exe toast -a "My Application" -t "Title" "Line 1" "Line 2" "Line 3"
```
