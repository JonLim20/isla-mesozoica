"""Makes sounds for the game with ElevenLabs: the voices on the radio, and sound effects from a line of text.

    python3 tools/elevenlabs_sounds.py <output folder> [part of a name ...]
    python3 tools/prepare_sounds.py <that folder> assets/sounds [name ...]

Sounds already in the folder are not made (or paid for) again: delete one to have another go at it. The folder's `clean`
subfolder keeps the voices as they came, before they are put through the radio. Needs ffmpeg, numpy and an ElevenLabs
key, either in ELEVENLABS_API_KEY or added to the requests by the network it runs on.
"""
import json
import os
import subprocess
import sys
import urllib.error
import urllib.request

import numpy as np

API = "https://api.elevenlabs.io/v1/"
RATE = 44100

# Whoever answers the radio: take 1 of every line is the first voice, take 2 the second, and the game picks a take at random.
VOICES = ["IGRoDkfYV2Frq7Ly0PRu", "Nk0iUG137ZABNEQYgAMl"]
RADIO = {
    "radio_confirm_dock": "[annoyed, tense, low voice into a radio] Copy. Boat to the dock. [nervous] You'll have three hours. [annoyed] Don't. Be. Late.",
    "radio_confirm_hill": "[annoyed, tense, low voice into a radio] Copy. Helicopter to the high ground. Stand on the flare. [nervous] Three hours... [annoyed] no more.",
    "radio_arrived": "[tense, nervous, hushed and urgent] We're on station. [annoyed] MOVE!",
    "radio_leaving": "[nervous, tense, hurried] We're leaving in one minute! [annoyed] Where ARE you?",
    "radio_missed": "[annoyed, exhales sharply] You missed us. [tense] Call again. [annoyed] Next run is twelve hours out.",
    "radio_too_early": "[annoyed, impatient] Not yet. [tense] Bring us all five.",
}

DRY = " Single isolated sound, close and dry, no background, no music."
PROTO = "Stocky boar-sized horned-faced dinosaur with a parrot beak, deep gravelly throat like a warthog and a bellowing koala, reptilian, never a bleat: "
BABY = "Baby of a stocky horned-faced dinosaur with a parrot beak, small raspy creaking voice like a baby crocodile and a piglet, never a bleat: "
RAPTOR = "Movie raptor dinosaur with a piercing raspy voice: "
CREATURE = " Creature sound effect, one animal, close and dry, no background, no music."
FOLEY = " Foley sound effect, close and dry, no voice, no background, no music."
ONE = " One animal, close and dry, no background, no music."
# name: (takes, seconds, prompt)
EFFECTS = {
    # the Velociraptor's screeching voice (its first one sounded like a turkey)
    "velociraptor_call": (3, 1.2, RAPTOR + "a raspy screech with a snarling growl underneath." + CREATURE),
    "velociraptor_alarm": (2, 0.8, RAPTOR + "one sudden short harsh screech, a warning." + CREATURE),
    "velociraptor_threat": (2, 1.3, RAPTOR + "a gravelly snarl swelling into a hissing shriek." + CREATURE),
    "velociraptor_pack": (3, 1.6, RAPTOR + "a long piercing raspy screech with a growling edge, signalling its pack to attack." + CREATURE),
    "velociraptor_shutout": (2, 1.4, RAPTOR + "an angry frustrated shriek and snarl." + CREATURE),
    "velociraptor_hurt": (2, 0.7, RAPTOR + "one short pained raspy shriek." + CREATURE),
    "velociraptor_death": (1, 1.5, RAPTOR + "a last weak raspy screech fading into a long breath out." + CREATURE),
    "velociraptor_distress": (2, 1.5, RAPTOR + "a ragged raspy scream, terrified and in pain." + CREATURE),
    "velociraptor_young_call": (2, 0.8, RAPTOR + "as a tiny hatchling, a small soft raspy squeak, content." + CREATURE),
    "velociraptor_young_lost": (2, 1.3, RAPTOR + "as a tiny hatchling, thin raspy pleading screeches for its mother." + CREATURE),
    "velociraptor_courtship": (1, 3.0, "Baby raptor dinosaur, high thin raspy voice: a soft long high squeaky purr, tender." + CREATURE),
    # (takes 4 to 6 were made with: A small animal browsing a leafy shrub: leaves rustling and swishing, a twig shaking, quick soft leaf munch.)
    "eat_plants_small": (3, 0.9, "A hand rustling through a leafy bush and plucking a bunch of fresh leaves, crisp leafy rustle." + FOLEY),
    # (then slowed to 0.9 of its pitch)
    "eat_plants_large": (3, 1.4, "An elephant breaking big branches off a tree: heavy wood cracks and splinters, then thick crunching of wood and leaves." + FOLEY),
    # (the large ones were then slowed to 0.85 of their pitch)
    "eat_meat_small": (3, 1.1, "Zombie-film gore: a small piece of wet meat torn and ripped, slimy, fleshy, juicy." + FOLEY),
    "eat_meat_large": (3, 1.5, "Zombie-film gore: a huge slab of wet meat torn and ripped apart, slimy, fleshy, heavy and juicy." + FOLEY),
    "eat_fish": (3, 1.1, "A predator bites into a whole raw fish: slippery wet flesh tearing, thin bones crackling, a quick gulp. Foley, one bite only, close and dry, no voice, no growl, no background, no music."),
    # the rifle, put together by tools/mix_rifle.py
    "rifle_part": (2, 1.8, "One single supersonic high-calibre rifle gunshot, instant ear-splitting crack on top of a heavy bass thump, loud, violent and powerful." + DRY),
    "protoceratops_call": (3, 1.2, PROTO + "two low rolling grunts and a click of the beak, relaxed, calling to its group." + ONE),
    "protoceratops_alarm": (2, 0.7, PROTO + "two quick hard croaking barks, a sudden warning." + ONE),
    "protoceratops_threat": (2, 1.2, PROTO + "a harsh rattling growl ending in a loud snap of the beak." + ONE),
    "protoceratops_distress": (2, 1.6, PROTO + "hoarse frantic squealing grunts, terrified and in pain." + ONE),
    "protoceratops_hurt": (2, 0.5, PROTO + "one short hoarse pained grunt." + ONE),
    "protoceratops_death": (1, 1.6, PROTO + "a last weak croaking groan that fades into a long breath out." + ONE),
    "protoceratops_courtship": (1, 1.6, PROTO + "a soft low purring rumble with gentle beak clicks." + ONE),
    "protoceratops_young_call": (2, 0.8, BABY + "two tiny contented croaking chirps." + ONE),
    "protoceratops_young_lost": (2, 1.3, BABY + "pleading creaky yelps, repeated, calling for its mother." + ONE),
    # for when it charges at the spy, beside the roars it has
    "trex_roar_1": (1, 4.0, "An enraged Tyrannosaurus rex explodes into a furious full-power roar at its prey: instantly loud, harsh, distorted and screaming with rage, deep guttural chest bass under a tearing ragged edge, jaws snapping shut at the end." + ONE),
    "trex_roar_2": (1, 4.0, "Terrifying monster-sized theropod charging: explosive angry roar with heavy gurgling saliva rattle, deep sub-bass and a harsh screaming top, relentless and hateful, ending in heavy enraged snorts." + ONE),
    "arrow_land_ground": (3, 0.5, "An arrow thuds into hard earth and its shaft quivers." + DRY),
    "arrow_land_wall": (3, 0.8, "An arrow clatters off a concrete wall and drops, sharp and attention-grabbing." + DRY),
    "crank_loop": (1, 5.0, "A small hand-crank dynamo torch being wound steadily and quickly: whirring plastic gears, a rising and falling electric whine, light ratchet clicks at an even pace. Close and dry, no background, no music."),
    "grapple_throw": (2, 1.5, "A metal grappling hook is thrown on a rope, whirring briefly, then bites into a tree branch with a woody clunk as the rope pulls tight." + DRY),
    "nest_dismantle": (2, 2.0, "Someone pulling apart a small nest of twigs and dry leaves by hand, snapping and rustling." + DRY),
    "rifle_ready": (1, 0.6, "A small precise metal click of a rifle, then a faint clear ringing tone: the aimed shot is ready." + DRY),
    "rock_land": (3, 0.8, "A fist-sized rock hits hard ground with a sharp knock, then bounces and rolls to a stop." + DRY),
    "rock_throw": (2, 0.5, "A person throws a fist-sized rock, a short cloth rustle and a quick whoosh of the arm." + DRY),
    "smoke_burst": (2, 1.5, "A smoke bomb bursts with a sharp muffled pop and a sudden rush of gas." + DRY),
    "smoke_cloud_loop": (1, 9.0, "A smoke canister hissing steadily, soft pressurised gas. Close and dry, no background, no music."),
    "smoke_throw": (2, 0.8, "A person pulls a pin and throws a small metal canister, cloth whoosh." + DRY),
    "stunned_large": (2, 2.0, "A huge dinosaur startled by smoke, a confused choking grunt and heavy snorts." + DRY),
    "stunned_small": (2, 1.5, "A small dinosaur startled by smoke, a choked squeak and quick snorting sneezes." + DRY),
    "spy_climb_strain": (3, 4.0, "A man straining to haul himself up a tall tree, no words: effortful grunts with each pull, heavy breathing in between, a last gasp of relief at the top." + DRY),
}

# somebody walking, 8 seconds of it, to be cut into steps by tools/cut_steps.py (made as walk_<ground>)
WALK_END = ' One person, close microphone at the feet, dry recording, clear gap of silence between steps, no voice, no background, no music.'
WALKS = {
    "sand": 'Slow separate footsteps on soft dry beach sand, foley: a muffled press then a gritty hiss of grains sliding.',
    "water": 'A person wading slowly through shin-deep water: each step a leg pushes through with a full natural slosh, a splash, then droplets and trickles falling back.',
    "rock": 'A person in hiking boots walking slowly on bare solid stone: each step a hard heel knock and toe scrape with a little loose grit.',
    "leaves": 'A person in boots walking slowly on a damp jungle floor: each step a soft earthy press with moist leaves rustling and a small twig cracking.',
    "paving": 'A person in boots walking slowly on an old cracked outdoor pavement: each step a firm rubber sole tap with a light gritty scuff of dust.',
    "concrete": 'Slow separate boot steps on a smooth concrete floor indoors, foley: hard clean heel tap, faint dusty sole squeak, short echo.',
}
# the end screen's themes (made as music_...). The victory theme was then made three minutes long: uploaded to music/upload, and a composition
# plan of its first 26 s, four new parts (38, 32, 40 and 38 s) and its last 6 s.  Then the 38 s part was made again with the choir singing on to a new melody.
THEMES = {
    "music_extracted": 'Triumphant jungle tribal victory theme for the end of a survival adventure game on a dinosaur island. Massive tribal hand drums, log drums and taiko in a driving rhythm, wooden flutes, bright marimba, deep horns carrying a proud rising melody, wordless tribal choir joining at the peak. Starts at once with a big drum hit, builds, and ends on a grand final hit that rings out.',
    "music_lost": 'Dark defeat theme for the end of a survival game on a dinosaur island: the jungle has won. Slow heavy tribal drum like a failing heartbeat, low drones, a lonely breathy bamboo flute with a mournful falling melody, bone rattles, deep ominous low choir. Starts at once, tense and sorrowful, sparse, ends by fading into a last low drum and silence.',
}


def ask(path, body):
    key = os.environ.get("ELEVENLABS_API_KEY", "set-by-the-network")
    req = urllib.request.Request(API + path + "?output_format=mp3_44100_128", json.dumps(body).encode(), {"xi-api-key": key, "Content-Type": "application/json"})
    try:
        with urllib.request.urlopen(req, timeout=180) as r:
            return r.read()
    except urllib.error.HTTPError as e:
        sys.exit(f"ElevenLabs refused {path}: {e.code} {e.read().decode(errors='replace')[:600]}")


def over_the_radio(src, out, seed):
    """A voice through a small handheld set: a narrow band, pushed hard, static under it, a click at each end."""
    raw = subprocess.run(["ffmpeg", "-v", "error", "-i", src, "-ac", "1", "-ar", str(RATE), "-f", "f32le", "-"], capture_output=True, check=True).stdout
    x = np.frombuffer(raw, np.float32).astype(np.float64)
    loud = np.flatnonzero(np.abs(x) > np.abs(x).max() * 0.02)
    x = x[max(loud[0] - RATE // 20, 0) : loud[-1] + RATE // 10]
    rng = np.random.default_rng(seed)

    def band(v, lo, hi):
        f = np.maximum(np.fft.rfftfreq(len(v), 1 / RATE), 1e-3)
        return np.fft.irfft(np.fft.rfft(v) / np.sqrt((1 + (lo / f) ** 8) * (1 + (f / hi) ** 8)), len(v))

    lead, tail = int(0.12 * RATE), int(0.22 * RATE)
    v = np.concatenate([np.zeros(lead), x, np.zeros(tail)])
    v = band(v, 380, 3200)
    v = np.tanh(2.2 * v / np.quantile(np.abs(v), 0.99)) * 0.6
    hiss = band(rng.standard_normal(len(v)), 500, 4500)
    hiss /= np.abs(hiss).max()
    # the static swells where nobody is speaking
    n = RATE // 20
    env = np.convolve(np.abs(v), np.ones(n) / n, "same")
    y = v + hiss * (0.05 + 0.17 * np.exp(-env * 14))
    for at in (0, len(y) - int(0.04 * RATE)):
        k = band(rng.standard_normal(int(0.04 * RATE)), 800, 5000) * np.exp(-np.arange(int(0.04 * RATE)) / RATE * 120)
        y[at : at + len(k)] += 0.7 * k / np.abs(k).max()
    subprocess.run(["ffmpeg", "-v", "error", "-y", "-f", "f32le", "-ar", str(RATE), "-ac", "1", "-i", "-", out], input=(y * 0.8).astype(np.float32).tobytes(), check=True)


def main():
    folder, only = sys.argv[1], sys.argv[2:]
    clean = os.path.join(folder, "clean")
    os.makedirs(clean, exist_ok=True)
    wanted = lambda name: not only or any(o in name for o in only)
    for line, text in RADIO.items():
        for k, voice in enumerate(VOICES, 1):
            name = f"{line}_{k}"
            src = os.path.join(clean, name + ".mp3")
            if not wanted(name):
                continue
            if not os.path.exists(src):
                sound = ask("text-to-speech/" + voice, {"text": text, "model_id": "eleven_v4", "voice_settings": {"stability": 0.5}})
                open(src, "wb").write(sound)
                print("made", name, flush=True)
            over_the_radio(src, os.path.join(folder, name + ".wav"), k)
    for base, (takes, secs, prompt) in EFFECTS.items():
        for take in range(1, takes + 1):
            name = base if takes == 1 and base != "rifle_ready" else f"{base}_{take}"
            path = os.path.join(folder, name + ".mp3")
            if not wanted(name) or os.path.exists(path):
                continue
            body = {"text": prompt, "duration_seconds": secs, "prompt_influence": 0.5, "model_id": "eleven_text_to_sound_v3", "loop": base.endswith("_loop")}
            open(path, "wb").write(ask("sound-generation", body))
            print("made", name, flush=True)
    extra = [("walk_" + g, "sound-generation", {"text": p + WALK_END, "duration_seconds": 8, "prompt_influence": 0.5, "model_id": "eleven_text_to_sound_v3"}) for g, p in WALKS.items()]
    extra += [(n, "music", {"prompt": p, "music_length_ms": 32000, "model_id": "music_v2_5"}) for n, p in THEMES.items()]
    for name, path, body in extra:
        out = os.path.join(folder, name + ".mp3")
        if wanted(name) and not os.path.exists(out):
            open(out, "wb").write(ask(path, body))
            print("made", name, flush=True)


main()
