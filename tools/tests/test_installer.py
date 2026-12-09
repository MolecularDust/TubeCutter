"""Installer metadata and upgrade safety, without installing or touching app profiles."""
from pathlib import Path
import plistlib
import platform
import subprocess
import tempfile
import time
import unittest
import xml.etree.ElementTree as ET

ROOT = Path(__file__).resolve().parents[2]


class InstallerPagesTests(unittest.TestCase):
    def test_pages_match_both_payload_architectures_and_minimum_os(self):
        for architecture in ["Apple silicon", "Intel"]:
            with tempfile.TemporaryDirectory() as output:
                subprocess.run(["python3", str(ROOT / "tools/installer/pkg/make_pages.py"), output, "13.0", architecture], check=True)
                page = (Path(output) / "en.lproj/welcome.html").read_text()
                self.assertIn(f"macOS 13.0 or newer on a Mac with {architecture}", page)
                self.assertNotIn("@MIN_MACOS@", page)
                self.assertNotIn("@CPU_LABEL@", page)


@unittest.skipUnless(platform.system() == "Darwin", "macOS package script")
class InstallerUpgradeTests(unittest.TestCase):
    def test_package_accepts_legacy_identity_at_the_fixed_application_path(self):
        # Inspect a real pkgbuild output, not just the input component dictionary.
        with tempfile.TemporaryDirectory() as output:
            work = Path(output)
            root = work / "root"
            contents = root / "TubeCutter.app/Contents"
            (contents / "MacOS").mkdir(parents=True)
            (contents / "Info.plist").write_bytes(plistlib.dumps({
                "CFBundleIdentifier": "com.mike.tubecutter.electron",
                "CFBundleShortVersionString": "0.2.1",
                "CFBundleVersion": "0.2.1",
                "CFBundlePackageType": "APPL",
                "CFBundleExecutable": "TubeCutter",
            }))
            executable = contents / "MacOS/TubeCutter"
            executable.write_text("#!/bin/sh\nexit 0\n")
            executable.chmod(0o755)
            components = work / "components.plist"
            subprocess.run(["pkgbuild", "--analyze", "--root", str(root), str(components)], check=True, capture_output=True)
            subprocess.run(["python3", str(ROOT / "tools/installer/configure_components.py"), str(components)], check=True)
            package = work / "test.pkg"
            subprocess.run(["pkgbuild", "--root", str(root), "--component-plist", str(components), "--identifier", "local.mike.TubeCutter.MigrationTest", "--version", "0.2.1", "--install-location", "/Applications", str(package)], check=True, capture_output=True)
            expanded = work / "expanded"
            subprocess.run(["pkgutil", "--expand", str(package), str(expanded)], check=True)
            info = ET.parse(expanded / "PackageInfo").getroot()
            self.assertEqual(info.attrib["install-location"], "/Applications")
            self.assertEqual(info.attrib["relocatable"], "false")
            self.assertEqual(info.find("bundle").attrib["path"], "./TubeCutter.app")
            self.assertIn("com.mike.tubecutter.electron", [b.attrib["id"] for b in info.findall("upgrade-bundle/bundle")])
            self.assertNotIn("com.mike.tubecutter.electron", [b.attrib["id"] for b in info.findall("strict-identifier/bundle")])
            self.assertEqual(info.findall("relocate/bundle"), [])

    def test_postinstall_refuses_to_launch_legacy_or_wrong_version(self):
        for identifier, version in [("com.mike.videodownloader", "0.1.1"), ("com.mike.tubecutter.electron", "0.2.0")]:
            with tempfile.TemporaryDirectory() as output:
                work = Path(output)
                contents = work / "TubeCutter.app/Contents"
                (contents / "MacOS").mkdir(parents=True)
                (contents / "Info.plist").write_bytes(plistlib.dumps({"CFBundleIdentifier": identifier, "CFBundleShortVersionString": version}))
                executable = contents / "MacOS/TubeCutter"
                executable.write_text("#!/bin/sh\nexit 0\n")
                executable.chmod(0o755)
                script = (ROOT / "tools/installer/pkg/scripts/postinstall").read_text().replace("app=/Applications/TubeCutter.app", f"app='{contents.parent}'").replace("@VERSION@", "0.2.1")
                result = subprocess.run(["/bin/sh"], input=script, capture_output=True, text=True)
                self.assertEqual(result.returncode, 1)
                self.assertIn("Refusing to open an older copy", result.stderr)

    def test_running_app_blocks_install_without_being_terminated(self):
        # argv[0] models only our disposable sleep process; no real app is launched or stopped.
        child = subprocess.Popen(["/Applications/TubeCutter.app/Contents/MacOS/video-downloader", "30"], executable="/bin/sleep")
        try:
            time.sleep(0.1)
            result = subprocess.run(["/bin/sh", str(ROOT / "tools/installer/pkg/scripts/preinstall")], capture_output=True, text=True)
            self.assertEqual(result.returncode, 1)
            self.assertIn("Quit it before installing", result.stderr)
            self.assertIsNone(child.poll())
        finally:
            child.terminate()
            child.wait()


if __name__ == "__main__":
    unittest.main()
