# The mouse rule stops counting (ADR-0100), as the administrator, once its file is gone: a removal of the package and
# the one command's both run this.
apply() {
@apply@
}
if [ -e @control@ ]; then
    # udev gives a device its old rights once more at the event that follows the rule's end, and Ubuntu 22.04's at every
    # one, so they are taken after it. A device keeps them where another rule gives them at that event too; what a rule
    # for other events alone gave comes back when the device is plugged in again or the PC restarts.
    apply || echo "@product@: the mouse rule counts until the next restart" >&2
    for path in @uinput@ $(udevadm trigger --dry-run --verbose --tag-match=@tag@ 2>/dev/null || true); do
        facts=$(udevadm info --query=property "$path" 2>/dev/null || true)
        printf '%s\n' "$facts" | grep -q '^CURRENT_TAGS=.*:@rights@:' ||
            setfacl -b "$(printf '%s\n' "$facts" | sed -n 's/^DEVNAME=//p')" 2>/dev/null || true
    done
fi
