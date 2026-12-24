"""Write model notes for the fixed test cards and print them for reading.

    python evals/notes.py target/release/ideate gemma4:26b 11434 [card numbers]

Uses a local model only. The rule check says what broke. It cannot say whether a note is
any good, so read them.
"""
import json
import pathlib
import subprocess
import sys
import tempfile
import time

sys.stdout.reconfigure(encoding="utf-8")
program, model, port = sys.argv[1:4]
wanted = {int(n) for n in sys.argv[4:]}
cards = pathlib.Path(__file__).with_name("cards.jsonl").read_text("utf-8").splitlines()
writers = ["glitch", "sterling", "morse", "riff"]
with tempfile.TemporaryDirectory() as folder:
    for number, line in enumerate(cards):
        if wanted and number not in wanted:
            continue
        card = json.loads(line)
        path = pathlib.Path(folder, f"{number}.json")
        path.write_text(line, "utf-8")
        start = time.time()
        run = subprocess.run(
            [program, "assist", "--idea", str(path), "--model", model, "--port", port,
             "--writer", writers[number % 4]],
            capture_output=True, encoding="utf-8")
        print(f"\n===== {number} {card['title']} ({time.time() - start:.0f} s)")
        print("card:", card["premise"], "\ntest:", card["test"])
        if run.returncode:
            print("REFUSED:", run.stderr.strip())
            continue
        reply = json.loads(run.stdout)
        for field, text in reply["notes"].items():
            print(f"  {field}: {text}")
        print(f"  calls {reply['rounds']}, removed {reply['removed']}")
        for problems in reply["problems"]:
            for p in problems:
                print(f"    broke: {p['field']}: {p['reason']}")
