#!/bin/sh
# Exercise the notification action without contacting a user's desktop.
set -eu
worker=crates/peerctx/src/conflict/notice.sh
dir=$(mktemp -d)
trap 'rm -rf "$dir"' EXIT
export PATH="$dir:$PATH" PEERCTX_NOTICE_EPISODE='private $path with spaces'
export PEERCTX_NOTICE_FILE="$dir/episode" PEERCTX_NOTICE_EXE="$dir/cli with spaces" CALLS="$dir/calls"
printf '%s\n' '#!/bin/sh' 'echo Linux' >"$dir/uname"
printf '%s\n' '#!/bin/sh' 'echo "$ACTION"; exit "$STATUS"' >"$dir/notify-send"
printf '%s\n' '#!/bin/sh' 'echo "$*" >>"$CALLS"' >"$PEERCTX_NOTICE_EXE"
chmod +x "$dir/uname" "$dir/notify-send" "$PEERCTX_NOTICE_EXE"
printf '%s' "$PEERCTX_NOTICE_EPISODE" >"$PEERCTX_NOTICE_FILE"
ACTION='' STATUS=0 sh "$worker"
test ! -e "$CALLS"
ACTION=view STATUS=0 sh "$worker"
test "$(cat "$CALLS")" = resolve
rm "$CALLS"
if ACTION='' STATUS=1 sh "$worker"; then exit 1; fi
test ! -e "$PEERCTX_NOTICE_FILE"
ACTION=view STATUS=0 sh "$worker"
test ! -e "$CALLS"
