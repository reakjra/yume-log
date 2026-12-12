#!/usr/bin/env bash
set -euo pipefail

line() {
    if [[ -n "$2" ]]; then
        printf '%s: %s\n' "$1" "$2"
    fi
}

vulkan_field() {
    awk -F ' = ' -v field="$1" '
        /^GPU[0-9]+:/ { gpu++ }
        $1 ~ field { value[gpu] = $2 }
        /DISCRETE_GPU/ && !discrete { discrete = gpu }
        END { print value[discrete ? discrete : 1] }
    ' <<<"$vulkan"
}

vulkan=$(vulkaninfo --summary 2>/dev/null || true)
gpu=$(vulkan_field deviceName | sed -E 's/ \(RADV.*\)//')
if [[ -z "$gpu" ]]; then
    gpu=$(lspci 2>/dev/null | grep -iE 'vga|3d' | head -n 1 | sed -E 's/^[^:]+:[^:]+: //; s/ \(rev .*\)//' || true)
fi

cpu=$(awk -F ': ' '/^model name/ { print $2; exit }' /proc/cpuinfo \
    | sed -E 's/\((R|TM)\)//g; s/ [0-9]+-Core Processor//; s/ CPU @.*//')
ram=$(awk '/^MemTotal/ { pairs = $2 / 2097152; print (pairs > int(pairs) ? int(pairs) + 1 : pairs) * 2 " GB" }' /proc/meminfo)
distro=$(. /etc/os-release && printf '%s' "${PRETTY_NAME:-$NAME}")

line CPU "$cpu"
line GPU "$gpu"
line Driver "$(vulkan_field driverInfo)"
line RAM "$ram"
line Distro "$distro"
line Kernel "$(uname -r)"
line Desktop "${XDG_CURRENT_DESKTOP:-}${XDG_SESSION_TYPE:+ ($XDG_SESSION_TYPE)}"
