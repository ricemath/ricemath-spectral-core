"""Write compact verification evidence from completed cargo-mutants outcome files.

Only structured outcomes are read. Build and test logfiles are not read.
Run with one or more outcomes.json paths and --output docs/sverif/mutation.json.
"""

import argparse
import json
from pathlib import Path


def summarize(path: Path) -> dict:
    """Keep counts and every missed mutant from a completed campaign."""
    data = json.loads(path.read_text(encoding="utf-8"))
    if data["end_time"] is None:
        message = "The mutation campaign has not finished."
        raise ValueError(message)
    missed = [
        outcome["scenario"]["Mutant"]["name"]
        for outcome in data["outcomes"]
        if outcome["summary"] == "MissedMutant"
    ]
    if len(missed) != data["missed"]:
        message = "The missed count does not match the structured outcomes."
        raise ValueError(message)
    return {
        "cargo_mutants_version": data["cargo_mutants_version"],
        "start_time": data["start_time"],
        "end_time": data["end_time"],
        "counts": {
            name: data[name]
            for name in ("total_mutants", "caught", "missed", "unviable", "timeout")
        },
        "missed_mutants": sorted(missed),
    }


def main() -> None:
    """Write the evidence; refuse an incomplete campaign."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("outcomes", type=Path, nargs="+")
    parser.add_argument("--output", type=Path, required=True)
    args = parser.parse_args()
    records = [summarize(path) for path in args.outcomes]
    args.output.parent.mkdir(parents=True, exist_ok=True)
    args.output.write_text(json.dumps(records, indent=2) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
