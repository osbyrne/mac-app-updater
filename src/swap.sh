# The staging directory lives alongside the app so both moves stay on one volume.
set -eu
pid=$1
dir=$2
target=$3
i=0
while kill -0 "$pid" 2>/dev/null; do
    i=$((i + 1))
    if [ "$i" -ge 300 ]; then
        /bin/rm -rf "$dir"
        exit 1
    fi
    sleep 0.1
done
/bin/mv "$target" "$dir/previous.app" || exit 1
if ! /bin/mv "$dir/new.app" "$target" || ! /usr/bin/open "$target"; then
    if [ -e "$target" ]; then /bin/mv "$target" "$dir/failed.app"; fi
    /bin/mv "$dir/previous.app" "$target"
    /usr/bin/open "$target"
fi
/bin/rm -rf "$dir"
