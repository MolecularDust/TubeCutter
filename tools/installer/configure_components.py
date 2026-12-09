"""Keep the install path fixed when replacing the legacy Tauri bundle identity."""
from pathlib import Path
import plistlib
import sys

path = Path(sys.argv[1])
components = plistlib.loads(path.read_bytes())
found_app = False


def configure(entries):
    global found_app
    for component in entries:
        component["BundleIsRelocatable"] = False
        component["BundleOverwriteAction"] = "upgrade"
        if component["RootRelativeBundlePath"].removeprefix("./") == "TubeCutter.app":
            # The old app is com.mike.videodownloader. A strict identity check makes
            # PackageKit install Electron under TubeCutter.localized instead of
            # replacing /Applications/TubeCutter.app, even with relocation disabled.
            component["BundleHasStrictIdentifier"] = False
            found_app = True
        configure(component.get("ChildBundles", []))


configure(components)
if not found_app:
    raise SystemExit("The installer payload has no TubeCutter.app root bundle")
path.write_bytes(plistlib.dumps(components))
