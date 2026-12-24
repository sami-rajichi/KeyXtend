# Ends each program that runs from one of the folders after $1 and whose path the system shows with $1 at its end. The
# package's removal and the one command's both run this (ADR-0112).
ends() {
    end=$1
    shift
    for exe in /proc/[0-9]*/exe; do
        # Another account's program tells nothing.
        [ -e "$exe" ] || continue
        path=$(readlink "$exe" 2>/dev/null || true)
        id=${exe#/proc/}
        for folder; do
            case $path in "$folder"/*"$end") kill "${id%/exe}" 2>/dev/null || true ;; esac
        done
    done
}
