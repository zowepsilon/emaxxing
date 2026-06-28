# Source - https://superuser.com/a/1934844
# Posted by beedell.roke_julian_lockhart
# Retrieved 2026-06-28, License - CC BY-SA 4.0

#!/usr/bin/env sh
for f in serif sans-serif monospace cursive fantasy system-ui emoji math fangsong ui-serif ui-sans-serif ui-monospace ui-rounded
do printf "%-15s → %s\n" "$f" "$(fc-match "$f")"
done

