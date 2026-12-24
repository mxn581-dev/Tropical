# Fixed bootstrap, entered as namespace root by unshare. No eval or shell input.
set -eu
mount -in -t tmpfs -o nosuid,nodev,size=128m tmpfs "$1"
cd "$1"
mkdir -p usr/lib tmp work dev
for src in /usr/bin /usr/lib64 /usr/lib/*-linux-gnu /usr/lib/python3* /usr/lib/gcc /usr/include /usr/share; do
    if test -d "$src" && ! test -L "$src"; then
        mkdir -p ".$src"
        mount -in --bind "$src" ".$src"
        mount -in -o remount,bind,ro,nosuid,nodev ".$src"
    fi
done
ln -s usr/bin bin
ln -s usr/lib lib
ln -s usr/lib64 lib64
mount -in --bind "$2" work
mount -in -o remount,bind,nosuid,nodev work
shift 2
# /work is a disposable tree of regular files, never the actual workspace.
exec chroot . /usr/bin/setpriv --no-new-privs --bounding-set=-all --inh-caps=-all --ambient-caps=-all -- /bin/sh -ec 'cd /work; exec "/usr/bin/$@"' runner "$@"
