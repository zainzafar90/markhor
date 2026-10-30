trap '' TERM HUP INT
printf '.'
IFS= read -r line
[ "$line" = done ] && exit 0
kill -TERM -"$$"
sleep "$1"
kill -KILL -"$$"
