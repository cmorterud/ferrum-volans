#!/usr/bin/env bash
# Gives a rented machine a screen that nobody sees, so that the game can be timed in a real window on its graphics card:
#
#     scripts/gpu_screen.sh <folder for its files> [display]
#
# It starts an X server on the NVIDIA card itself. A virtual one (Xvfb) would leave the card out of showing the picture, and that
# is what a window is timed for. The part of NVIDIA's driver that X needs comes from Ubuntu, in the version of the driver that is
# already there, and is unpacked next to it: installing it would replace the driver. Needs sudo.
set -euo pipefail
folder=$(mkdir -p "$1" && cd "$1" && pwd)
display="${2:-:7}"

sudo -n apt-get -o Acquire::Retries=5 update > "$folder/apt.txt" 2>&1
sudo -n DEBIAN_FRONTEND=noninteractive apt-get -o Acquire::Retries=5 install -y --no-install-recommends \
  xserver-xorg-core x11-utils libx11-6 libx11-xcb1 libxcursor1 libxi6 libxrandr2 libxkbcommon-x11-0 >> "$folder/apt.txt" 2>&1

version=$(nvidia-smi --query-gpu=driver_version --format=csv,noheader | head -1)
package="xserver-xorg-video-nvidia-${version%%.*}"
found=$(apt-cache madison "$package" "$package-server" | awk -v version="$version" 'index($3, version) == 1 { print $1 "=" $3; exit }')
if [ -z "$found" ]; then
  echo "Ubuntu has no $package for driver $version."
  exit 1
fi
(cd "$folder" && apt-get download "$found" >> apt.txt 2>&1 && dpkg -x ./*.deb driver)

# "00000001:00:00.0" is domain, bus, device and function in base 16. X wants "PCI:bus@domain:device:function" in base 10.
IFS=:. read -r domain bus device function < <(nvidia-smi --query-gpu=pci.bus_id --format=csv,noheader | head -1)
cat > "$folder/xorg.conf" << END
Section "Files"
  ModulePath "$folder/driver/usr/lib/x86_64-linux-gnu/nvidia/xorg"
  ModulePath "/usr/lib/xorg/modules"
EndSection
Section "Device"
  Identifier "card"
  Driver "nvidia"
  BusID "PCI:$((16#$bus))@$((16#$domain)):$((16#$device)):$((16#$function))"
  Option "AllowEmptyInitialConfiguration" "true"
EndSection
Section "Screen"
  Identifier "screen"
  Device "card"
  DefaultDepth 24
  SubSection "Display"
    Depth 24
    Virtual 1920 1080
  EndSubSection
EndSection
END
# Away from this script's output, or whoever reads that would wait for the server to end.
sudo -n /usr/lib/xorg/Xorg "$display" -config "$folder/xorg.conf" -logfile "$folder/xorg.log" -ac -nolisten tcp -noreset \
  > "$folder/xorg.txt" 2>&1 < /dev/null &
for _ in $(seq 30); do
  if DISPLAY="$display" xdpyinfo > "$folder/screen.txt" 2>&1; then
    grep -m1 dimensions "$folder/screen.txt"
    exit
  fi
  sleep 1
done
echo "The X server did not start:"
tail -n 30 "$folder/xorg.log" "$folder/xorg.txt" || true
exit 1
