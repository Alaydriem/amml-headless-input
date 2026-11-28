# The body of the ingame mise task: builds headless-input with the ingame-proof feature (pairing allowed without the
# switch), packages modmanager, then runs them in game through amml's mod-neutral runner (`mise run ingame-run`, see
# docs/ingame.md in amml). The steps of the run are in scripts/ingame-steps.sh.
set -e
amml="${usage_amml:-${AMML_DIR:-../amml}}"
[ -f "$amml/scripts/ingame-run.sh" ] || { echo "no amml checkout at '$amml' (--amml, else AMML_DIR, else ../amml)"; exit 1; }
amml="$(cd "$amml" && pwd -P)"
modmanager="${usage_modmanager:-${AMML_MODMANAGER_DIR:-../modmanager}}"
[ -f "$modmanager/mise.toml" ] || { echo "no modmanager checkout at '$modmanager' (--modmanager, else AMML_MODMANAGER_DIR, else ../modmanager)"; exit 1; }
modmanager="$(cd "$modmanager" && pwd -P)"

# the ingame-proof build, staged as its own dist folder
cargo build --release -p headless-input-amml --features ingame-proof
proof_dist="$PWD/target/ingame/dist"
rm -rf "$proof_dist"
mkdir -p "$proof_dist/@alaydriem/headless-input"
cp target/release/alaydriem_headless_input.dll "$proof_dist/@alaydriem/headless-input/"
cp src/amml/amml.hcl src/amml/icon.png "$proof_dist/@alaydriem/headless-input/"
mise --cd "$modmanager" run package
# the run proves an injected press before any real key, so the runner posts no F24 (the steps post the first real key)
args=(--instance "${usage_instance:?--instance is required}"
  --mod "$proof_dist/@alaydriem/headless-input" --mod "$modmanager/dist/@amml/modmanager"
  --world-copy headless-input
  --steps "$PWD/scripts/ingame-steps.sh"
  --no-key-feed)
mise --cd "$amml" run ingame-run -- "${args[@]}"
