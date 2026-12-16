# Values come from the scheduled CLI. Never evaluate repository paths or text.
exe=$PEERCTX_NOTICE_EXE
marker=$PEERCTX_NOTICE_FILE
episode=$PEERCTX_NOTICE_EPISODE
current() { [ -f "$marker" ] && [ "$(cat "$marker")" = "$episode" ]; }
current || exit 0
case "$(uname -s)" in
    Linux)
        action=$(notify-send --app-name=peerctx --expire-time=90000 --action='view=View conflict' \
            'peerctx needs your review' 'Local and shared commits have diverged. Open the resolver or run peerctx resolve.') || {
            current && rm -f "$marker"
            exit 1
        }
        [ "$action" = view ] || exit 0
        ;;
    Darwin)
        action=$(/usr/bin/osascript -e 'button returned of (display dialog "Local and shared commits have diverged." with title "peerctx" buttons {"Later", "View conflict"} default button "Later" giving up after 90)') || {
            current && rm -f "$marker"
            exit 1
        }
        [ "$action" = 'View conflict' ] || exit 0
        ;;
    *) exit 1 ;;
esac
current || exit 0
if ! "$exe" resolve </dev/null; then
    case "$(uname -s)" in
        Linux) notify-send --app-name=peerctx 'Review unfinished' 'Run peerctx resolve --terminal to review the current checkout.' ;;
        Darwin) /usr/bin/osascript -e 'display alert "Review unfinished" message "Run peerctx resolve --terminal to review the current checkout." giving up after 30' ;;
    esac
fi
