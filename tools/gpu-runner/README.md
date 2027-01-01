# GPU runner (Azure T4)

A real graphics card for timing the game and taking pictures of it, safe on a public repository.
Each GPU job gets a fresh Azure machine (`Standard_NC4as_T4_v3`: 4 processors, one NVIDIA T4) that
runs that one job and is then deleted. Between jobs there is no machine and nothing to pay.

It is shared with [Bellum Magnum](https://github.com/cmorterud/bellum-magnum), whose
`tools/gpu-runner` set it up and still builds its disk image, and with
[Calculus Belli](https://github.com/cmorterud/calculus-belli). These scripts are copies of theirs,
without the parts that set up Azure.

## How to use it

Give a pull request the `gpu-profile` label: that push and every later one is timed. Or run "GPU
profile" by hand in the Actions tab, on any branch. The table is in the run's summary: p50, p99,
slowest frame and average fps, main against the branch. The pictures and logs are in its
`gpu-profile` download.

By hand it can also time mechs instead of arenas (`what`: `mechs`): duels of the ready-made and
signature mechs, the aces, battles that an ace turns up in, and ten at once of each enemy that nobody
pilots. `missions` times every mission next to every arena and two battles, for when several changed
at once. `battles` has main and the branch take turns in a battle and in Freefall, for a change that is
meant to make those cheaper, or in the arenas, missions and battles in an arena (`battle-glacier`) that `arenas` names, for a
change that shows only there.

"Film the trailer" (`film-trailer.yml`) uses the machine for something else: it films the trailer's 36 scenes,
which takes about 33 minutes of it, and cuts them on GitHub's machine. It starts only by hand and takes turns with the profile.

A T4 on Linux is not a player's desktop. It shows what a change did to the frame times, not
whether the game is fast enough, and nothing about how it feels.

The machine has no screen, so the game must be able to draw without a window. `scripts/gpu_profile.sh`
runs it like this, and says what it reads:

    mech-app --no-window 1920x1080 --no-vsync --autotest 30
    mech-app --no-window 1920x1080 --autotest 15 --shots <folder>

A build with no `--no-window` in its usage text is not timed. If that is the branch's, the run fails.

## How a run goes

1. **guard** (GitHub's machine, never sees the key): `guard.mjs` lets through a manual run or a
   labelled pull request *from this repository*. A fork's never starts a machine.
2. **build** (GitHub's, no secrets): the game, from main and from the branch, so that nothing is
   compiled on paid time.
3. **launch** (GitHub's, environment `gpu`): signs in to Azure with no stored password, stops if
   this month's spend has reached the cap, waits up to 50 minutes if another repository is using
   the machine quota, and starts the machine with a runner that takes one job.
4. **profile** (the rented machine): `scripts/gpu_profile.sh`. It has no secrets, no sign-in to
   Azure and a token that can only read this repository, which is public anyway.
5. **teardown** (GitHub's, always): deletes the machine, its network card, its address, and the
   runner.
6. **sweep** (hourly): deletes any machine over 90 minutes old and anything else left behind. The
   other two repositories' sweeps cover the same machines. GitHub skips many of the hourly runs, so
   launch does the same sweep before it starts a machine.

All three repositories use Azure's resource group `rg-gpu-ci`, for its disk image and its network.
Their sweeps delete any machine there over 90 minutes old, so a job here must stay well under that:
the timing, which takes about 50 with every arena, is stopped after 60.

## Pull requests from strangers

- The workflow skips a fork's pull request, and `guard.mjs` refuses it again, whatever its label.
- GitHub gives a fork's run no secrets and no Azure sign-in, so it cannot rent a machine by
  changing the workflow either.
- A fork could still name a machine that is up for someone else's run and hope to get its one job.
  Requiring approval (step 4 below) is what stops that. Read a stranger's workflow changes before
  approving a run. What it could reach is a machine with no secrets that is about to be deleted.
- The machine's network refuses every connection from outside. Its disk goes with it, and its SSH
  key is thrown away as it is made.

Anyone who can push a branch here can use the `gpu` environment, as they can already change
everything else in the repository. Nobody else can.

## Setting it up (once)

1. **Azure**: in [Cloud Shell](https://shell.azure.com) (Bash), run `trust-this-repo.sh`. It lets
   this repository's `gpu` environment sign in, changes nothing else, and prints the values for
   step 3. **Do not run Bellum Magnum's `setup-azure.sh` with `GPU_REPO` set to this repository**:
   its entries have fixed names, so it would hand Bellum Magnum's sign-in to this one.
2. **GitHub App** ([new app](https://github.com/settings/apps/new)): one for this repository alone,
   so that a leaked key cannot touch another. No webhook, only on this account, and one repository
   permission: Administration, read and write (it registers the runner). Install it on this
   repository only, note its Client ID, and make a private key.
3. **Environment** ([new environment](https://github.com/cmorterud/ferrum-volans/settings/environments/new)):
   `gpu`, with any branch allowed so that labelled pull requests can use it.
   - variables: `AZURE_CLIENT_ID`, `AZURE_TENANT_ID`, `AZURE_SUBSCRIPTION_ID`, `AZURE_LOCATION`
     (from step 1), `GPU_APP_CLIENT_ID` (from step 2)
   - secret: `GPU_APP_KEY`, the whole private key file
4. **Forks** ([Settings, Actions, General](https://github.com/cmorterud/ferrum-volans/settings/actions)):
   require approval for all external contributors.

Until steps 1 to 3 are done, a run says what is missing and rents nothing. Repository variables:
`GPU_RUNNER` = `off` stops it, and `GPU_MONTHLY_CAP` changes the cap (120 dollars).

## Costs

$0.768 an hour in Japan West, only while a machine exists: about 20 cents a profile, and about 50 for
the trailer by the same price. Azure emails
at 50, 80 and 100% of the monthly budget, and launch refuses to start a machine once the month's
spend, all three repositories together, reaches the cap. Azure's figures run some hours late.
