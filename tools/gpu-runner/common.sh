# shellcheck shell=bash disable=SC2034
# Shared names for the GPU runner scripts (sourced, not run).
RG=rg-gpu-ci
GALLERY=gpu_ci_gallery
IMAGE=gpu-runner
VNET=gpu-ci-vnet
SUBNET=runners
SIZE=Standard_NC4as_T4_v3
REPO="${GITHUB_REPOSITORY:-cmorterud/ferrum-volans}"

# Deletes one runner VM and everything made for it. Missing pieces are fine.
delete_vm() {
  local name="$1"
  az vm delete -g "$RG" -n "$name" --yes --force-deletion true -o none 2>/dev/null ||
    az vm delete -g "$RG" -n "$name" --yes -o none 2>/dev/null || true
  az network nic delete -g "$RG" -n "$name-nic" -o none 2>/dev/null || true
  az network public-ip delete -g "$RG" -n "$name-ip" -o none 2>/dev/null || true
  az disk delete -g "$RG" -n "$name-os" --yes -o none 2>/dev/null || true
}

# The T4 quota holds one VM, shared with Bellum Magnum and Calculus Belli. GPU jobs wait up to
# QUOTA_WAIT_MINUTES (default 15) for it to come free, then fail.
CORES=4 # what $SIZE needs
quota_deadline=$(( SECONDS + ${QUOTA_WAIT_MINUTES:-15} * 60 ))

quota_usage() { # "used limit" for the NCasT4_v3 family in $AZURE_LOCATION
  az vm list-usage -l "$AZURE_LOCATION" --query "[].[name.value, currentValue, limit, name.localizedValue]" -o tsv |
    awk -F'\t' 'tolower($1 " " $4) ~ /ncas.*t4/ { print $2, $3; exit }'
}

# Sleeps until the next look at the quota, or fails once the wait is used up.
quota_pause() {
  if [ "$SECONDS" -ge "$quota_deadline" ]; then
    echo "::error::The T4 quota was still in use after ${QUOTA_WAIT_MINUTES:-15} minutes ($1). Run this again later."
    return 1
  fi
  echo "The T4 quota is in use ($1); waiting for it to come free."
  sleep "${QUOTA_POLL_SECONDS:-30}"
}

# Returns once a VM fits. An unreadable quota counts as free: Azure has the last word.
wait_for_quota() {
  local used limit
  while read -r used limit < <(quota_usage) && [ -n "${limit:-}" ] && [ $(( used + CORES )) -gt "$limit" ]; do
    quota_pause "$used of $limit cores" || return 1
  done
}

# Creates the GPU VM $NAME with its public IP and NIC; the arguments go to
# `az vm create`. Another repository can take the cores between the check and the
# create, so a create refused for quota goes back to waiting, holding nothing.
create_gpu_vm() {
  local log
  log=$(mktemp)
  while true; do
    wait_for_quota || return 1
    local tags=("gpu-runner=$NAME" "created=$(date -u +%s)")
    az network public-ip create -g "$RG" -n "$NAME-ip" -l "$AZURE_LOCATION" --sku Standard --tags "${tags[@]}" -o none || return 1
    az network nic create -g "$RG" -n "$NAME-nic" -l "$AZURE_LOCATION" --vnet-name "$VNET" --subnet "$SUBNET" \
      --public-ip-address "$NAME-ip" --tags "${tags[@]}" -o none || return 1
    if az vm create -g "$RG" -n "$NAME" -l "$AZURE_LOCATION" --size "$SIZE" \
      --nics "$NAME-nic" --os-disk-name "$NAME-os" --security-type Standard --admin-username azureuser \
      --tags "${tags[@]}" -o none "$@" 2>"$log"; then
      cat "$log" >&2
      return 0
    fi
    cat "$log" >&2
    grep -qiE 'QuotaExceeded|exceed.*quota' "$log" || return 1
    delete_vm "$NAME"
    quota_pause "Azure refused the VM" || return 1
  done
}
