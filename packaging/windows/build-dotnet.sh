#!/usr/bin/env bash
# Publishes the .NET parts of the Windows program, from Linux or from Windows (Git Bash):
#   <out>/dotnet/host/     the plugin host, with the .NET runtime
#   <out>/dotnet/sensors/  the LibreHardwareMonitor helper, with the .NET runtime
#   <out>/plugins/<name>/  the bundled plugins
# Usage: packaging/windows/build-dotnet.sh [out]        (default: target/windows-dist)
#
# The runtime travels with the program: nothing to install, as with the original, and .NET 8
# no longer gets updates to install. The two programs keep separate folders because they
# bring different copies of System.CodeDom, System.Threading.AccessControl and of the
# WindowsBase, System.Drawing and Microsoft.VisualBasic facades.
set -euo pipefail

root=$(cd "$(dirname "$0")/../.." && pwd)
mkdir -p "${1:-$root/target/windows-dist}"
out=$(cd "${1:-$root/target/windows-dist}" && pwd)
# Everything the compiler writes goes here, nothing in the folders of the original.
work="$root/target/dotnet-work"
marker="$out/.build-dotnet"

command -v dotnet >/dev/null || { echo "ERROR: dotnet not found (.NET SDK 8)" >&2; exit 1; }
# Only folders this script made are emptied.
if [ ! -e "$marker" ] && { [ -e "$out/dotnet" ] || [ -e "$out/plugins" ]; }; then
  echo "ERROR: $out already has a dotnet or plugins folder that is not from this script" >&2
  exit 1
fi
rm -rf "$out/dotnet" "$out/plugins"
touch "$marker"

# publish <project> <destination> [more options]
publish() {
  local project=$1 destination=$2
  shift 2
  echo "== publish $project"
  dotnet publish "$root/$project" -c Release -r win-x64 -o "$out/$destination" \
    --artifacts-path "$work" -p:DebugType=none -p:NuGetAuditMode=all \
    -p:WarningsAsErrors=NU1903%3BNU1904 --nologo -v quiet --disable-build-servers "$@"
}

publish dotnet/InfoPanel.Plugins.Host.Rs dotnet/host --self-contained -p:RestoreLockedMode=true
if [ -d "$root/dotnet/InfoPanel.Sensors.Libre" ]; then
  publish dotnet/InfoPanel.Sensors.Libre dotnet/sensors --self-contained \
    -p:SatelliteResourceLanguages=en
fi
# The pin changes what Extras restores: its lock file is left alone by naming one that is
# not there.
publish InfoPanel.Extras/InfoPanel.Extras.csproj plugins/InfoPanel.Extras --self-contained false \
  -p:Platform=x64 -p:NuGetLockFilePath="$work/no-lock-file.json" \
  -p:CustomAfterMicrosoftCommonTargets="$root/packaging/windows/pin-vulnerable.targets"
publish InfoPanel.StopWatch/InfoPanel.StopWatch.csproj plugins/InfoPanel.StopWatch \
  --self-contained false -p:Platform=x64 -p:RestoreLockedMode=true

# Symbols are not shipped, as the installer of the original leaves them out.
find "$out/dotnet" "$out/plugins" -name '*.pdb' -delete

echo "== files in $out (bytes)"
(cd "$out" && find dotnet plugins -type f -printf '%10s  %p\n' | LC_ALL=C sort -k2)
echo "== totals"
(cd "$out" && for folder in dotnet/* plugins/*; do
  find "$folder" -type f -printf '%s\n' |
    awk -v name="$folder" '{ total += $1; n++ } END { printf "%12d bytes %4d files  %s\n", total, n, name }'
done)
