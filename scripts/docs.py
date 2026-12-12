"""Check relative Markdown links in the checkout or extracted Linux bundle."""
from pathlib import Path
import re
import sys

root = Path(sys.argv[1]) if len(sys.argv) > 1 else Path(".")
missing = []
for doc in [*root.glob("*.md"), *(root / "docs").rglob("*.md")]:
    for link in re.findall(r"\]\(([^)\s]+)\)", doc.read_text(encoding="utf-8")):
        if "://" in link:
            continue
        path, _, fragment = link.partition("#")
        target = doc.parent / path if path else doc
        if not target.exists():
            missing.append(f"{doc} -> {link}")
        elif fragment and target.suffix == ".md":
            headings = re.findall(r"^#+ (.+)$", target.read_text(encoding="utf-8"), re.M)
            anchors = {re.sub(r"[^\w -]", "", h.lower()).replace(" ", "-") for h in headings}
            if fragment not in anchors:
                missing.append(f"{doc} -> {link}")
if missing:
    raise SystemExit("\n".join(missing))
