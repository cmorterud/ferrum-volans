#!/usr/bin/env bash
# Lets this repository's `gpu` environment sign in to the GPU runner that Bellum Magnum set up
# (tools/gpu-runner/README.md). Run it in Azure Cloud Shell (Bash) once. It adds one trust entry
# and changes nothing else: the entries of Bellum Magnum and Calculus Belli stay as they are.
# Safe to run again.
#
# The entry names this repository and its owner by GitHub's fixed numbers, so nobody can take
# over the trust by taking over a name, and only the `gpu` environment, which a pull request from
# a fork cannot reach.
set -euo pipefail
SUBJECT="repo:cmorterud@18387442/ferrum-volans@1507587885:environment:gpu"
SUB=""
for id in $(az account list --query "[?state=='Enabled'].id" -o tsv); do
  if [ "$(az group exists -n rg-gpu-ci --subscription "$id")" = true ]; then SUB="$id"; break; fi
done
az account set --subscription "${SUB:?no subscription here has the GPU runner (rg-gpu-ci)}"
APP_ID=$(az ad app list --display-name bellum-gpu-ci --query "[0].appId" -o tsv)
if [ -z "$(az ad app federated-credential list --id "${APP_ID:?no bellum-gpu-ci app here}" --query "[?subject=='$SUBJECT'].name" -o tsv)" ]; then
  az ad app federated-credential create --id "$APP_ID" -o none --parameters "{\"name\": \"ferrum-volans-gpu\", \"issuer\": \"https://token.actions.githubusercontent.com\", \"subject\": \"$SUBJECT\", \"audiences\": [\"api://AzureADTokenExchange\"]}"
fi
echo "Trusted now:"
az ad app federated-credential list --id "$APP_ID" --query "[].subject" -o tsv
echo
echo "AZURE_CLIENT_ID        $APP_ID"
echo "AZURE_TENANT_ID        $(az account show --query tenantId -o tsv)"
echo "AZURE_SUBSCRIPTION_ID  $SUB"
echo "AZURE_LOCATION         $(az group show -n rg-gpu-ci --query location -o tsv)"
