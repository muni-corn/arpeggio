{
  config,
  ...
}:
{
  languages.rust = {
    enable = true;
    channel = "nightly";
  };

  outputs.default = config.languages.rust.crane.import ./. { };
}
