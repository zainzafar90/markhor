trap 'touch signalled; exit 0' TERM
printf '%s\n' ready

while read -r line; do
    case "$line" in
        *'"subtype":"interrupt"'*)
            if [ -f answer-interrupt ]; then
                sleep 0.08
                printf '%s\n' '{"type":"result","subtype":"success","session_id":"refresh-session","is_error":false,"result":"stopped","usage":{}}'
            fi
            ;;
    esac
done
