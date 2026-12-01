{
  config,
  pkgs,
  ...
}:
let
  pname = "arpeggio";
  buildInputs = [ ];
  nativeBuildInputs = with pkgs; [
    autoPatchelfHook
    pkg-config
  ];
in
{
  languages.rust = {
    enable = true;
    channel = "nightly";
    wild.enable = true;
  };

  packages = buildInputs ++ nativeBuildInputs;

  outputs.default =
    let
      args = {
        crateOverrides = pkgs.defaultCrateOverrides // {
          ${pname} = attrs: {
            inherit buildInputs nativeBuildInputs;
            runtimeDependencies = buildInputs;
          };
        };
      };
    in
    config.languages.rust.import ./. args;
}
