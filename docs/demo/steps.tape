# The steps of the recording, shared by the light and the dark version.
# make.sh puts the theme and the output file in front of this file and
# starts vhs inside a clone of the demo repository, with a copy of it at
# ../before and with ascore on PATH.

Set Shell bash
Set FontSize 20
Set Width 800
Set Height 560
Set Padding 16
Set TypingSpeed 40ms
Set Framerate 12

Hide
Type "PS1='$ '" Enter
Type "clear" Enter
Show

Type "ascore ." Enter
Sleep 3s

Type "clear" Enter
# The report has long lines; fold wraps them at spaces instead of mid-word.
Type "ascore findings . --limit 1 | fold -s -w 60" Enter
Sleep 7s

Type "clear" Enter
Type "sed -i.bak 10d src/common.js" Enter
Sleep 1s
Type "ascore compare ../before ." Enter
Sleep 6s
