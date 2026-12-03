#!/usr/bin/env python3
"""Generates the migration that adds to the catalog the strength exercises Garmin has published since.

- Garmin Connect gives the exercises and the muscles of each one, plus their names in English and Spanish.
- The FIT SDK gives the numeric ids. It is released later than Connect, so some ids may be missing: those
  are read from a temporary workout, created in the Connect account of `gccli`, exported as FIT and deleted.
- The local database is only read, to know which exercises are already there.

Exercises for which Garmin lists no muscles (stretches and mobility) are not strength ones and are ignored.
"""
import ast
import hashlib
import io
import json
import os
import re
import sqlite3
import struct
import subprocess
import sys
import tempfile
import zipfile
from pathlib import Path

import requests
import yaml

from commons import CATEGORIES_YAML_FILE, DDL_DIR, EXERCISES_YAML_FILE, PROJ_DIR

CATALOG_URL = "https://connect.garmin.com/web-data/exercises/Exercises.json"
NAMES_URL = "https://connect.garmin.com/web-translations/exercise_types/exercise_types{}.properties"
SDK_URL = "https://pypi.org/pypi/garmin-fit-sdk/json"

DB_FILE = (
    Path(os.environ.get("XDG_DATA_HOME") or Path.home() / ".local" / "share")
    / "strength-coach-for-garmin"
    / "database.db"
)

GENERIC_ID = 65535
PROBE_STEPS = 40
PROPER_NOUNS = ("Swiss", "Bulgarian", "Romanian", "Russian", "Turkish", "Arnold", "Bosu", "TRX", "Pallof", "Zercher")

# Garmin muscle -> region of the body model. Hips have no region of their own
MUSCLES = {
    "ABDUCTORS": "gluteal",
    "ABS": "abs",
    "ADDUCTORS": "adductors",
    "BICEPS": "biceps",
    "CALVES": "calves",
    "CHEST": "chest",
    "FOREARM": "forearm",
    "GLUTES": "gluteal",
    "HAMSTRINGS": "hamstring",
    "HIPS": None,
    "LATS": "upper-back",
    "LOWER_BACK": "lower-back",
    "OBLIQUES": "obliques",
    "QUADS": "quadriceps",
    "SHOULDERS": "deltoids",
    "TRAPS": "trapezius",
    "TRICEPS": "triceps",
}


def fail(message):
    print(f"ERROR: {message}")
    sys.exit(1)


def fetch(url):
    response = requests.get(url, timeout=60)
    response.raise_for_status()
    return response


def fetch_names(suffix):
    text = fetch(NAMES_URL.format(suffix)).content.decode("utf-8")
    return dict(line.split("=", 1) for line in text.splitlines() if "=" in line)


def fetch_sdk_types():
    """Types of the FIT profile. The SDK is parsed as data: none of its code is run."""
    package = fetch(SDK_URL).json()
    wheel = next(u for u in package["urls"] if u["packagetype"] == "bdist_wheel")
    content = fetch(wheel["url"]).content
    if hashlib.sha256(content).hexdigest() != wheel["digests"]["sha256"]:
        fail("The FIT SDK download is corrupt")
    source = zipfile.ZipFile(io.BytesIO(content)).read("garmin_fit_sdk/profile.py").decode("utf-8")
    profile = next(
        node.value
        for node in ast.parse(source).body
        if isinstance(node, ast.Assign) and node.targets[0].id == "Profile"
    )
    return package["info"]["version"], ast.literal_eval(profile)["types"]


def sdk_ids(types, type_name):
    # The SDK names are the Connect ones in lowercase, without the "_" Connect puts before a leading digit
    return {
        (f"_{name}" if name[0].isdigit() else name).upper(): number
        for number, name in types.get(type_name, {}).items()
    }


def read_database():
    if not DB_FILE.exists():
        fail(f"There is no database at {DB_FILE}")
    db = sqlite3.connect(f"{DB_FILE.as_uri()}?mode=ro", uri=True)
    try:
        version = db.execute("PRAGMA user_version").fetchone()[0]
        categories = {name: number for number, name in db.execute("SELECT id, name FROM EXERCISE_CATEGORY")}
        exercises = {(category, number): name for category, number, name in db.execute("SELECT category, id, name FROM EXERCISE")}
        muscles = {name for (name,) in db.execute("SELECT name FROM MUSCLE")}
    finally:
        db.close()
    return version, categories, exercises, muscles


def map_muscles(exercise):
    """(muscle, is_primary) of an exercise, with the secondary ones promoted when no primary has a region"""
    unknown = {*exercise["primaryMuscles"], *exercise["secondaryMuscles"]} - set(MUSCLES)
    if unknown:
        fail(f"Garmin uses muscles with no equivalence in MUSCLES: {', '.join(sorted(unknown))}")
    primary = sorted({MUSCLES[m] for m in exercise["primaryMuscles"]} - {None})
    secondary = sorted({MUSCLES[m] for m in exercise["secondaryMuscles"]} - {None, *primary})
    if not primary:
        primary, secondary = secondary, []
    return [(m, 1) for m in primary] + [(m, 0) for m in secondary]


def read_fit_steps(data):
    """{step index: (category, exercise id)} of a workout FIT"""
    steps, definitions = {}, {}
    pos, end = data[0], data[0] + struct.unpack_from("<I", data, 4)[0]
    while pos < end:
        header = data[pos]
        pos += 1
        if not header & 0x80 and header & 0x40:
            endian = ">" if data[pos + 1] else "<"
            message, count = struct.unpack_from(f"{endian}HB", data, pos + 2)
            pos += 5
            fields = [(data[pos + i * 3], data[pos + i * 3 + 1]) for i in range(count)]
            pos += count * 3
            developer_size = 0
            if header & 0x20:
                developer_size = sum(data[pos + 2 + i * 3] for i in range(data[pos]))
                pos += 1 + data[pos] * 3
            definitions[header & 0x0F] = (endian, message, fields, developer_size)
            continue
        endian, message, fields, developer_size = definitions[(header >> 5) & 0x03 if header & 0x80 else header & 0x0F]
        values = {}
        for number, size in fields:
            if size == 2:
                values[number] = struct.unpack_from(f"{endian}H", data, pos)[0]
            pos += size
        pos += developer_size
        # workout_step: message_index, exercise_category and exercise_name
        if message == 27:
            steps[values[254]] = (values.get(10), values.get(11))
    return steps


def gccli(*args):
    try:
        return subprocess.run(["gccli", "workouts", *args], check=True, stdout=subprocess.PIPE, text=True).stdout
    except FileNotFoundError:
        fail("gccli is needed to read the ids missing in the FIT SDK")
    except subprocess.CalledProcessError as error:
        fail(f"gccli workouts {args[0]} failed with code {error.returncode}")


def probe_ids(keys):
    """{(category name, exercise name): (category, exercise id)} as Connect writes them in a workout FIT"""
    sport = {"sportTypeId": 5, "sportTypeKey": "strength_training", "displayOrder": 3}
    found = {}
    for start in range(0, len(keys), PROBE_STEPS):
        chunk = keys[start:start + PROBE_STEPS]
        workout = {
            "workoutName": "Catalog probe (temporary)",
            "sportType": sport,
            "workoutSegments": [{
                "segmentOrder": 1,
                "sportType": sport,
                "workoutSteps": [{
                    "type": "ExecutableStepDTO",
                    "stepOrder": order,
                    "stepType": {"stepTypeId": 3, "stepTypeKey": "interval", "displayOrder": 3},
                    "endCondition": {"conditionTypeId": 10, "conditionTypeKey": "reps", "displayOrder": 10, "displayable": True},
                    "endConditionValue": 10.0,
                    "category": category,
                    "exerciseName": name,
                } for order, (category, name) in enumerate(chunk, 1)],
            }],
        }
        with tempfile.TemporaryDirectory() as tmp:
            json_file, fit_file = Path(tmp) / "workout.json", Path(tmp) / "workout.fit"
            json_file.write_text(json.dumps(workout), encoding="utf-8")
            workout_id = str(json.loads(gccli("upload", str(json_file), "--json"))["workoutId"])
            try:
                gccli("download", workout_id, "--output", str(fit_file))
                steps = read_fit_steps(fit_file.read_bytes())
            finally:
                print(f"  Deleting the temporary workout {workout_id}")
                gccli("delete", workout_id, "--force")
        if len(steps) != len(chunk):
            fail(f"Connect exported {len(steps)} steps out of {len(chunk)}")
        found.update(zip(chunk, (steps[index] for index in sorted(steps))))
    return found


def sentence_case(name):
    words = [w if w in PROPER_NOUNS else w.lower() for w in name.split(" ")]
    return " ".join(words)[:1].upper() + " ".join(words)[1:]


def translate(category, name, english, spanish):
    """Names of an exercise, and whether Connect has both of them"""
    # The keys without category are shared, and for some exercises they hold the name of another one
    keys = (f"{category}_{name}", f"exercise_type_{name}")
    en = next((english[k].strip() for k in keys if english.get(k)), None)
    es = next((spanish[k].strip() for k in keys if spanish.get(k)), None)
    fallback = sentence_case(en or name.strip("_").replace("_", " "))
    return {"en": fallback, "es": es or fallback}, bool(en and es)


def add_translations(file, prefix, entries):
    """Inserts every entry after the last one of its group, leaving the rest of the file untouched"""
    text = file.read_text(encoding="utf-8")
    for key, group, names in entries:
        block = yaml.safe_dump({f"{prefix}_{key}": names}, allow_unicode=True, sort_keys=False, width=10_000)
        previous = list(re.finditer(rf"^{prefix}_{group}:\n(?:[ \t].*\n)+", text, re.MULTILINE))
        at = previous[-1].end() if previous else len(text)
        if at and text[at - 1] != "\n":
            block = f"\n{block}"
        text = text[:at] + block + text[at:]
    file.write_text(text, encoding="utf-8")


def sql_rows(rows):
    return ",\n".join(f"    {row}" for row in rows) + ";\n"


def build_ddl(categories, exercises):
    ddl = "--- New strength exercises of the Garmin catalog\n"
    if categories:
        ddl += "\nINSERT INTO EXERCISE_CATEGORY (id, name) VALUES\n"
        ddl += sql_rows(f"({number}, '{name}')" for name, number in categories)
    ddl += "\nINSERT INTO EXERCISE (category, id, name) VALUES\n"
    ddl += sql_rows(f"({e['category']}, {e['id']}, '{e['name']}')" for e in exercises)
    ddl += "\nINSERT INTO MUSCLE_EXERCISE (muscle, exercise_category, exercise_id, is_primary) VALUES\n"
    ddl += sql_rows(
        ", ".join(f"('{muscle}', {e['category']}, {e['id']}, {primary})" for muscle, primary in e["muscles"])
        for e in exercises
    )
    return ddl


def main():
    version, db_categories, db_exercises, db_muscles = read_database()
    last_ddl = max(int(f.name.split("_")[0]) for f in DDL_DIR.glob("[0-9]*_*.sql"))
    if last_ddl != version:
        fail(f"The database is at version {version} and the last migration is {last_ddl}: start the app to apply it")

    print("Downloading the Garmin catalog")
    catalog = fetch(CATALOG_URL).json()["categories"]
    english, spanish = fetch_names(""), fetch_names("_es")
    sdk_version, types = fetch_sdk_types()
    print(f"  {sum(len(c['exercises']) for c in catalog.values())} exercises in Connect, FIT SDK {sdk_version}")

    known = {(category, name) for (category, _), name in db_exercises.items()}
    category_ids = {**sdk_ids(types, "exercise_category"), **db_categories}
    new, ignored = [], 0
    for category, content in catalog.items():
        ids = sdk_ids(types, f"{category.lower()}_exercise_name")
        for name, exercise in content["exercises"].items():
            # The exercise named as its category is the generic one, stored without name
            generic = name == category and name not in ids
            category_id = category_ids.get(category)
            if (category_id, name) in known or (generic and (category_id, GENERIC_ID) in db_exercises):
                continue
            muscles = map_muscles(exercise)
            if not muscles:
                ignored += 1
                continue
            new.append({
                "key": (category, name),
                "category": category_id,
                "id": GENERIC_ID if generic else ids.get(name),
                "name": "" if generic else name,
                "muscles": muscles,
            })
    print(f"  {len(new)} new strength exercises, {ignored} without muscles ignored")

    without_id = [e for e in new if e["id"] is None or e["category"] is None]
    if without_id:
        print(f"Reading {len(without_id)} ids from a temporary Connect workout")
        probed = probe_ids([e["key"] for e in without_id])
        for exercise in without_id:
            category_id, number = probed[exercise["key"]]
            if exercise["category"] in (None, category_id) and number not in (None, GENERIC_ID):
                exercise["category"], exercise["id"] = category_id, number

    ready, pending, taken = [], [], set(db_exercises)
    for exercise in new:
        ids = (exercise["category"], exercise["id"])
        if None in ids:
            pending.append((exercise["key"], "no id"))
        elif ids in taken:
            pending.append((exercise["key"], f"its id {ids} belongs to {db_exercises.get(ids) or 'another one'}"))
        else:
            taken.add(ids)
            ready.append(exercise)
    if pending:
        print("Left out:")
        for (category, name), reason in pending:
            print(f"  {category}/{name}: {reason}")
    if not ready:
        print("There is nothing to add")
        return

    missing_muscles = {muscle for e in ready for muscle, _ in e["muscles"]} - db_muscles
    if missing_muscles:
        fail(f"These muscles are not in the database: {', '.join(sorted(missing_muscles))}")

    ready.sort(key=lambda e: (e["category"], e["id"]))
    new_categories = sorted(
        {e["key"][0]: e["category"] for e in ready if e["key"][0] not in db_categories}.items(), key=lambda c: c[1]
    )

    print("Added:")
    exercise_names, untranslated = [], []
    for exercise in ready:
        category, name = exercise["key"]
        names, complete = translate(category, name, english, spanish)
        key = f"{exercise['category']}_{exercise['id']}"
        exercise_names.append((key, rf"{exercise['category']}_(?!{GENERIC_ID}:)\d+", names))
        if not complete:
            untranslated.append(f"exercise_{key}")
        print(f"  {category}/{name} ({key}): {names['en']} / {names['es']}")
    category_names = []
    for category, number in new_categories:
        names, complete = translate(category, category, english, spanish)
        category_names.append((str(number), r"\d+", names))
        if not complete:
            untranslated.append(f"category_{number}")

    add_translations(EXERCISES_YAML_FILE, "exercise", exercise_names)
    add_translations(CATEGORIES_YAML_FILE, "category", category_names)
    # Last, as a running `make run` applies the migration as soon as it is written
    ddl_file = DDL_DIR / f"{last_ddl + 1:03}_garmin_catalog_update.sql"
    ddl_file.write_text(build_ddl(new_categories, ready), encoding="utf-8")

    print(f"Generated {ddl_file.relative_to(PROJ_DIR) if ddl_file.is_relative_to(PROJ_DIR) else ddl_file}")
    if untranslated:
        print(f"Connect lacks the names of these, review them in the translations: {', '.join(untranslated)}")


if __name__ == "__main__":
    main()
