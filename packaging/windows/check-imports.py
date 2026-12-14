"""Checks that every program and DLL in a folder loads only DLLs that are
in that folder or come with Windows, so foon starts on a Windows without
the Visual C++ Redistributable.

    python packaging/windows/check-imports.py dist

Needs pefile (pip install pefile).
"""

import os
import sys

import pefile

# Windows' own, though not in System32 on every runner's image.
WINDOWS = ("api-ms-win-", "ext-ms-")
# The Visual C++ runtime, which foon links statically, and which a
# Windows without the Redistributable lacks.
RUNTIME = ("vcruntime", "msvcp", "concrt", "ucrtbased")


def main(folder):
    shipped = {name.lower() for name in os.listdir(folder)}
    system = os.path.join(os.environ.get("SystemRoot", r"C:\Windows"), "System32")
    failed = False
    for name in sorted(os.listdir(folder)):
        if not name.lower().endswith((".exe", ".dll")):
            continue
        image = pefile.PE(os.path.join(folder, name), fast_load=True)
        image.parse_data_directories(
            directories=[pefile.DIRECTORY_ENTRY["IMAGE_DIRECTORY_ENTRY_IMPORT"]]
        )
        for entry in getattr(image, "DIRECTORY_ENTRY_IMPORT", []):
            dll = entry.dll.decode().lower()
            if dll.startswith(RUNTIME):
                print(f"{name}: loads {dll}, the Visual C++ runtime")
                failed = True
            elif dll in shipped or dll.startswith(WINDOWS):
                continue
            elif not os.path.exists(os.path.join(system, dll)):
                print(f"{name}: loads {dll}, which neither ships nor comes with Windows")
                failed = True
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1]))
