#!/usr/bin/env python3
"""Prints the figures of Zero Hour's units, buildings and weapons, to write our own rules by.

Reads the original 1.04 values from the history of vendor/superhackers/GeneralsGamePatch2. Those
files are EA's (its TERMS.md: modding guidelines, not the GPL): never copy them or their text into
this repository. Single figures go into crates/g2-rules/data, with a `src:` comment.

Usage: scripts/zh-figures.py roster          the table in docs/ZERO_HOUR.md
       scripts/zh-figures.py show NAME...    an object, weapon, upgrade, science or power
"""
import re
import subprocess
import sys

REPO = "vendor/superhackers/GeneralsGamePatch2"
RETAIL = "c245f91"  # "Add retail INI, STR and WND data for Zero Hour 1.04"
INI = "GeneralsZH/Data/INI/"

# Side, kind, Zero Hour's object, our name, the alpha's model folder ("-": it has none that fits).
ROSTER = """
EU unit AmericaVehicleDozer | EU Bulldozer | eu_constructionunit
EU unit AmericaVehicleChinook | EU Harvester | eu_harvester
EU unit AmericaInfantryRanger | EU Recon Trooper | eu_riflesoldier
EU unit AmericaInfantryMissileDefender | EU Rocket Trooper | eu_rocketsoldier
EU unit AmericaInfantryPathfinder | EU Sniper | eu_elitesnipersoldier
EU unit AmericaInfantryColonelBurton | EU Commando | eu_commando
EU unit AmericaVehicleHumvee | EU Fox LRV | eu_lightreconvehicle
EU unit AmericaVehicleMedic | EU APC | eu_apc
EU unit AmericaTankCrusader | EU Aegis Tank | eu_mediumcannontank
EU unit AmericaTankPaladin | EU Heavy Assault Laser | eu_heavylasertank
EU unit AmericaTankAvenger | EU Assault APC | eu_apcassault
EU unit AmericaTankMicrowave | EU Railgun Tank | eu_heavyrailguntank
EU unit AmericaVehicleTomahawk | EU Howitzer | eu_mediumrocketvehicle
EU unit AmericaVehicleSentryDrone | EU Sentry Drone | -
EU unit AmericaVehicleScoutDrone | EU Spy Drone | eu_spydrone
EU unit AmericaVehicleComanche | EU Longbow | eu_lightrockethelo
EU unit AmericaJetRaptor | EU Fighter | -
EU unit AmericaJetStealthFighter | EU Stealth Helicopter | eu_lightstealthhelo
EU unit AmericaJetAurora | EU Bomber | eu_airbomber
EU building AmericaCommandCenter | EU Command Center | es_commandcenter
EU building AmericaPowerPlant | EU Power Plant | es_powerplant
EU building AmericaSupplyCenter | EU Supply Center | es_supplycenter
EU building AmericaBarracks | EU Barracks | es_barracks
EU building AmericaWarFactory | EU War Factory | es_warfactory
EU building AmericaAirfield | EU Airfield | es_airfield
EU building AmericaStrategyCenter | EU Tech Lab | es_techstructurea
EU building AmericaSupplyDropZone | EU Supply Drop Zone | es_techstructureb
EU building AmericaPatriotBattery | EU Rocket Turret | es_basedefenserocket
EU building AmericaFireBase | EU Cannon Turret | es_basedefensecannon
EU building AmericaParticleCannonUplink | EU Orbital Cannon | es_orbitalcannon
APA unit ChinaVehicleDozer | APA Crane | au_constructionunit
APA unit ChinaVehicleSupplyTruck | APA Harvester | au_harvester
APA unit ChinaInfantryRedguard | APA Red Guard | au_riflesoldier
APA unit ChinaInfantryTankHunter | APA Tank Hunter | au_rocketsoldier
APA unit ChinaInfantryHacker | APA Saboteur | au_saboteur
APA unit ChinaInfantryBlackLotus | APA Commando | au_commando
APA unit ChinaTankBattleMaster | APA Warlord Tank | au_mediumcannontank
APA unit ChinaTankOverlord | APA Heavy Tank | au_heavycannontank
APA unit ChinaTankGattling | APA Gatling Tank | au_mediumguntank
APA unit ChinaTankDragon | APA Dragon Tank | au_mediumflametank
APA unit ChinaTankECM | APA Shadow Tank | au_mediumstealthtank
APA unit ChinaVehicleTroopCrawler | APA Troop Carrier | au_lightreconvehicle
APA unit ChinaVehicleListeningOutpost | APA Listening Post | -
APA unit ChinaVehicleInfernoCannon | APA Thunderfist | au_heavycannonartillery
APA unit ChinaVehicleNukeLauncher | APA Sunstorm | au_heavynukeartillery
APA unit ChinaJetMIG | APA Fighter | au_airfighter
APA unit ChinaVehicleHelix | APA Air Transport | au_airtransport
APA building ChinaCommandCenter | APA Command Center | as_commandcenter
APA building ChinaPowerPlant | APA Power Plant | as_powerplant
APA building ChinaSupplyCenter | APA Supply Center | as_supplycenter
APA building ChinaBarracks | APA Barracks | as_barracks
APA building ChinaWarFactory | APA War Factory | as_warfactory
APA building ChinaAirfield | APA Airfield | as_airfield
APA building ChinaPropagandaCenter | APA Tech Lab | as_techstructurea
APA building ChinaSpeakerTower | APA Propaganda Tower | as_propagandatower
APA building ChinaInternetCenter | APA Network Center | as_warfactoryadvanced
APA building ChinaBunker | APA Bunker | as_bunker
APA building ChinaGattlingCannon | APA Gatling Turret | as_basedefensegun
APA building ChinaNuclearMissileLauncher | APA Nuclear Silo | as_nuclearsilo
GLA unit GLAInfantryWorker | GLA Worker | gu_constructionunit
GLA unit GLAInfantryRebel | GLA Rebel | gu_rebelsoldier
GLA unit GLAInfantryTunnelDefender | GLA RPG Trooper | gu_rocketsoldier
GLA unit GLAInfantryTerrorist | GLA Terrorist | gu_terrorsoldier
GLA unit GLAInfantryAngryMobNexus | GLA Angry Mob | gu_angrymob
GLA unit GLAInfantryHijacker | GLA Hijacker | -
GLA unit GLAInfantrySaboteur | GLA Saboteur | -
GLA unit GLAInfantryJarmenKell | GLA Agent | gu_commando
GLA unit GLAVehicleTechnicalChassisOne | GLA Technical | gu_lightreconvehicle
GLA unit GLATankScorpion | GLA Scorpion Tank | gu_mediumcannontank
GLA unit GLATankMarauder | GLA Shrapnel Tank | gu_heavyshrapneltank
GLA unit GLAVehicleQuadCannon | GLA Gun Truck | gu_mediumcannontruck
GLA unit GLAVehicleRocketBuggy | GLA Rocket Buggy | gu_lightrocketvehicle
GLA unit GLAVehicleToxinTruck | GLA Mobile Chemist | gu_lightchemicalvehicle
GLA unit GLAVehicleRadarVan | GLA Radar Van | gu_lightcastervehicle
GLA unit GLAVehicleCombatBike | GLA Combat Cycle | -
GLA unit GLAVehicleBattleBus | GLA Battle Bus | gu_battlebus
GLA unit GLAVehicleBombTruck | GLA Bomb Truck | gu_lightbombvehicle
GLA unit GLAVehicleScudLauncher | GLA Rocket Artillery | gu_heavyrocketartillery
GLA building GLACommandCenter | GLA Command Center | gs_commandcenter
GLA building GLASupplyStash | GLA Supply Stash | gs_supplycenter
GLA building GLABarracks | GLA Barracks | gs_barracks
GLA building GLAArmsDealer | GLA War Factory | gs_warfactory
GLA building GLATunnelNetwork | GLA Tunnel Network | gs_tunnelnetwork
GLA building GLAStingerSite | GLA Rocket Site | gs_basedefenserocket
GLA building GLADemoTrap | GLA Demo Trap | -
GLA building GLAPalace | GLA Tech Lab | gs_techstructurea
GLA building GLABlackMarket | GLA Black Market | gs_techstructureb
GLA building GLAScudStorm | GLA Scud Storm | gs_scudstorm
"""


def git(*args):
    return subprocess.run(["git", "-C", REPO, *args], check=True, capture_output=True).stdout.decode("latin-1")


def blocks(text):
    """Top-level blocks: (kind, name, lines without comments); a block ends at an unindented End."""
    kind = name = None
    body = []
    for raw in text.splitlines():
        line = raw.split(";")[0].rstrip()
        if not line.strip():
            continue
        indented = line[0].isspace()
        if kind is None:
            m = re.match(r"(Object|ObjectReskin|Weapon|Armor|Upgrade|Science|SpecialPower|Rank)\s+(\S+)", line)
            if m and not indented:
                kind, name, body = m[1], m[2], [line]
        elif not indented and line.strip().lower() == "end":
            yield kind, name, body
            kind = None
        else:
            body.append(line)


def load():
    files = [f for f in git("ls-tree", "-r", "--name-only", RETAIL, INI).splitlines() if f.endswith(".ini")]
    wanted = [f for f in files if "/Object" in f or re.search(r"/(Weapon|Armor|Upgrade|Science|SpecialPower|Rank)\.ini$", f)]
    found = {}
    for f in wanted:
        for kind, name, body in blocks(git("show", f"{RETAIL}:{f}")):
            found.setdefault((("Object" if kind == "ObjectReskin" else kind), name), body)
    return found


def value(body, key, default=""):
    for line in body or []:
        m = re.match(rf"\s*{key}\s*=\s*(.*)", line)
        if m:
            return m[1].strip()
    return default


def number(s):
    try:
        return f"{float(s.split()[0]):g}"
    except (ValueError, IndexError):
        return "-"


def requires(body):
    out, inside = [], False
    for line in body:
        word = line.strip()
        if word == "Prerequisites":
            inside = True
        elif inside and word.lower() == "end":
            break
        elif inside:
            out.append(word.split("=")[1].strip())
    return out


def weapon_text(found, name):
    w = found.get(("Weapon", name))
    if not w:
        return ""
    clip, reload = number(value(w, "ClipSize", "0")), number(value(w, "ClipReloadTime", "0"))
    shots = f", {clip} then {reload} ms" if clip not in ("0", "-") else ""
    return (f"{number(value(w, 'PrimaryDamage'))} {value(w, 'DamageType').lower().replace('_', ' ')}"
            f" at {number(value(w, 'AttackRange'))}, {value(w, 'DelayBetweenShots', '-').split(' ')[0]} ms{shots}")


def roster():
    found = load()
    rows = [r for r in ROSTER.strip().splitlines()]
    entries = [([*r.split("|")[0].split()], r.split("|")[1].strip(), r.split("|")[2].strip()) for r in rows]
    ours = {key[2]: name for key, name, _ in entries}
    missing = []
    for side, title in [("EU", "EU (USA)"), ("APA", "APA (China)"), ("GLA", "GLA")]:
        for kind in ["unit", "building"]:
            print(f"\n### {title}: {kind}s\n")
            power = " Power |" if kind == "building" else ""
            print(f"| Ours | Zero Hour's | Cost | Time | Hit points |{power} First weapon | Needs | Alpha model |")
            print("|" + "---|" * (9 if power else 8))
            for (s, k, zh), name, model in entries:
                if (s, k) != (side, kind):
                    continue
                body = found.get(("Object", zh))
                if not body:
                    missing.append(zh)
                    continue
                weapons = [m[1] for l in body if (m := re.match(r"\s*Weapon\s*=\s*PRIMARY\s+(\S+)", l)) and m[1] != "NONE"]
                needs = ["a general's point" if "SCIENCE" in n else " or ".join(ours.get(o, o) for o in n.split())
                         for n in requires(body)]
                source = found.get(("Object", "GLAVehicleTechnical")) if zh.endswith("ChassisOne") else body
                cells = [name, re.sub(r"^(America|China|GLA)(Vehicle|Infantry|Tank|Jet)?|ChassisOne$|Nexus$", "", zh),
                         number(value(source, "BuildCost")), number(value(source, "BuildTime")),
                         number(value(body, "MaxHealth"))]
                if power:
                    cells.append(number(value(body, "EnergyProduction", "0")))
                cells += [weapon_text(found, weapons[0]) if weapons else "", ", ".join(needs), model]
                print("| " + " | ".join(cells) + " |")
    if missing:
        sys.exit(f"not found: {missing}")


if __name__ == "__main__":
    if sys.argv[1:] == ["roster"]:
        roster()
    elif len(sys.argv) > 2 and sys.argv[1] == "show":
        found = load()
        for (kind, name), body in found.items():
            if name in sys.argv[2:]:
                print("\n".join(body))
    else:
        sys.exit(__doc__)
