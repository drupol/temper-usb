{
  lib,
  rustPlatform,
  versionCheckHook,
}:

rustPlatform.buildRustPackage {
  pname = "temper-usb";
  version = "1.0.0";

  __structuredAttrs = true;

  src = lib.fileset.toSource {
    root = ../../..;
    fileset = lib.fileset.unions [
      ../../../Cargo.toml
      ../../../Cargo.lock
      ../../../src
    ];
  };

  cargoHash = "sha256-W735PG0QRwMslmchns7kLXAVBgjZCMAt8rOqn7/1Lmo=";

  doInstallCheck = true;
  nativeInstallCheckInputs = [ versionCheckHook ];

  meta = {
    description = "A command-line utility for reading temperature and humidity from USB TEMPer sensors on Linux";
    homepage = "https://github.com/drupol/temper-usb";
    license = lib.licenses.eupl12;
    mainProgram = "temper-usb";
    maintainers = with lib.maintainers; [ drupol ];
    platforms = lib.platforms.linux;
  };
}
