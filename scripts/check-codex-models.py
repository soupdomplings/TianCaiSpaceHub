"""Check or regenerate the three protocol fragments from a local OpenAI Codex snapshot.

Source (Apache-2.0): https://github.com/openai/codex/blob/cfbdbdcc4a6308425c91e70d30fca332f1bdd530/codex-rs/models-manager/models.json
The input is public build data. No network or client configuration is needed.
"""

import argparse
import hashlib
import json
from pathlib import Path

CATALOG = Path(__file__).resolve().parents[1] / "src/ai_gateway/catalog"
SNAPSHOT = "46a084eb29fd60c0c70794695f30cf0a427f02622e5c5888001bd010de64d8cb"
MODELS = ("gpt-6.2-sol", "gpt-6.2-astra", "gpt-6.3-astra")
# The Hub owns selection, names, visibility, order and channels. Neither account
# plans nor product prompts should appear as availability promises from a relay.
LOCAL_FIELDS = {
    "slug", "priority", "display_name", "description", "visibility",
    "supported_in_api", "available_in_plans", "availability_nux", "upgrade",
}


def extract(source: Path) -> dict:
    data = source.read_bytes().replace(b"\r\n", b"\n")
    if hashlib.sha256(data).hexdigest() != SNAPSHOT:
        raise SystemExit("Expected the reviewed Codex models.json snapshot; see script header")
    models = {}
    for row in json.loads(data)["models"]:
        slug = row["slug"]
        if slug in MODELS:
            if slug in models:
                raise SystemExit(f"Duplicate source: {slug}")
            models[slug] = {k: v for k, v in row.items() if k not in LOCAL_FIELDS}
    if models.keys() != set(MODELS):
        raise SystemExit("Incomplete Codex catalog")
    return models


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("source", type=Path, help="codex-rs/models-manager/models.json")
    parser.add_argument("--write", action="store_true", help="regenerate instead of checking")
    args = parser.parse_args()
    for slug, model in extract(args.source).items():
        path = CATALOG / (slug + ".json")
        if args.write:
            path.write_text(json.dumps(model, ensure_ascii=False, indent=2) + "\n",
                            encoding="utf-8", newline="\n")
        actual = json.loads(path.read_bytes())
        fields = set(model) | set(actual)
        changed = sorted(k for k in fields
                         if k not in model or k not in actual or actual[k] != model[k])
        if changed:
            raise SystemExit(f"{slug}: mismatched fields: {changed}")
        print(f"{slug}: {len(fields)} protocol fields match")


if __name__ == "__main__":
    main()
