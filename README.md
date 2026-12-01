<p align="center">
  <a href="https://mythicsim.com/wow-forever/sim">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset=".github/assets/banner-dark.svg">
      <img alt="MythicSim Forever Engine, a Rust combat simulator for World of Warcraft: Forever" src=".github/assets/banner-light.svg" width="100%">
    </picture>
  </a>
</p>

<p align="center">
  <a href="https://github.com/sage3648/mythicsim-forever-engine/actions/workflows/ci.yml"><img alt="Engine checks" src="https://img.shields.io/github/actions/workflow/status/sage3648/mythicsim-forever-engine/ci.yml?branch=main&style=flat-square&label=checks&labelColor=191d22"></a>
  <a href="rust-toolchain.toml"><img alt="Rust toolchain" src="https://img.shields.io/badge/dynamic/toml?url=https%3A%2F%2Fraw.githubusercontent.com%2Fsage3648%2Fmythicsim-forever-engine%2Fmain%2Frust-toolchain.toml&query=%24.toolchain.channel&style=flat-square&label=rust&logo=rust&logoColor=white&labelColor=191d22&color=ea6f2f"></a>
  <a href="LICENSE"><img alt="MIT license" src="https://img.shields.io/badge/license-MIT-ea6f2f?style=flat-square&labelColor=191d22"></a>
  <a href="https://mythicsim.com/wow-forever/sim"><img alt="Sim on MythicSim" src="https://img.shields.io/badge/sim-mythicsim.com-ea6f2f?style=flat-square&labelColor=191d22"></a>
  <a href="https://discord.gg/9c3EnKJcDK"><img alt="Discord" src="https://img.shields.io/badge/discord-join-5865f2?style=flat-square&logo=discord&logoColor=white&labelColor=191d22"></a>
</p>

The simulation engine behind every WoW Forever sim on
[MythicSim](https://mythicsim.com/wow-forever/sim): Quick Sims, stat weights, Best Gear, the
Droptimizer, the tier, trinket and race boards, the Build Lab and the healer sims.

## Classes and specs

Every class, with its damage, tank and healer specs.

| | Class | Specs |
| :-: | --- | --- |
| <img src="https://wow.zamimg.com/images/wow/icons/large/classicon_druid.jpg" width="28" height="28" alt=""> | **Druid** | <img src="https://wow.zamimg.com/images/wow/icons/medium/spell_nature_starfall.jpg" width="18" height="18" alt=""> Balance&emsp;<img src="https://wow.zamimg.com/images/wow/icons/medium/ability_druid_catform.jpg" width="18" height="18" alt=""> Feral&emsp;<img src="https://wow.zamimg.com/images/wow/icons/medium/ability_racial_bearform.jpg" width="18" height="18" alt=""> Feral Bear&emsp;<img src="https://wow.zamimg.com/images/wow/icons/medium/spell_nature_healingtouch.jpg" width="18" height="18" alt=""> Restoration |
| <img src="https://wow.zamimg.com/images/wow/icons/large/classicon_hunter.jpg" width="28" height="28" alt=""> | **Hunter** | <img src="https://wow.zamimg.com/images/wow/icons/medium/ability_hunter_beasttaming.jpg" width="18" height="18" alt=""> Beast Mastery&emsp;<img src="https://wow.zamimg.com/images/wow/icons/medium/ability_marksmanship.jpg" width="18" height="18" alt=""> Marksmanship&emsp;<img src="https://wow.zamimg.com/images/wow/icons/medium/ability_hunter_swiftstrike.jpg" width="18" height="18" alt=""> Survival |
| <img src="https://wow.zamimg.com/images/wow/icons/large/classicon_mage.jpg" width="28" height="28" alt=""> | **Mage** | <img src="https://wow.zamimg.com/images/wow/icons/medium/spell_holy_magicalsentry.jpg" width="18" height="18" alt=""> Arcane&emsp;<img src="https://wow.zamimg.com/images/wow/icons/medium/spell_fire_firebolt02.jpg" width="18" height="18" alt=""> Fire&emsp;<img src="https://wow.zamimg.com/images/wow/icons/medium/spell_frost_frostbolt02.jpg" width="18" height="18" alt=""> Frost |
| <img src="https://wow.zamimg.com/images/wow/icons/large/classicon_paladin.jpg" width="28" height="28" alt=""> | **Paladin** | <img src="https://wow.zamimg.com/images/wow/icons/medium/spell_holy_holybolt.jpg" width="18" height="18" alt=""> Holy&emsp;<img src="https://wow.zamimg.com/images/wow/icons/medium/spell_holy_devotionaura.jpg" width="18" height="18" alt=""> Protection&emsp;<img src="https://wow.zamimg.com/images/wow/icons/medium/spell_holy_auraoflight.jpg" width="18" height="18" alt=""> Retribution |
| <img src="https://wow.zamimg.com/images/wow/icons/large/classicon_priest.jpg" width="28" height="28" alt=""> | **Priest** | <img src="https://wow.zamimg.com/images/wow/icons/medium/spell_holy_powerwordshield.jpg" width="18" height="18" alt=""> Discipline&emsp;<img src="https://wow.zamimg.com/images/wow/icons/medium/spell_holy_guardianspirit.jpg" width="18" height="18" alt=""> Holy&emsp;<img src="https://wow.zamimg.com/images/wow/icons/medium/spell_shadow_shadowwordpain.jpg" width="18" height="18" alt=""> Shadow |
| <img src="https://wow.zamimg.com/images/wow/icons/large/classicon_rogue.jpg" width="28" height="28" alt=""> | **Rogue** | <img src="https://wow.zamimg.com/images/wow/icons/medium/ability_rogue_eviscerate.jpg" width="18" height="18" alt=""> Assassination&emsp;<img src="https://wow.zamimg.com/images/wow/icons/medium/ability_backstab.jpg" width="18" height="18" alt=""> Combat&emsp;<img src="https://wow.zamimg.com/images/wow/icons/medium/ability_stealth.jpg" width="18" height="18" alt=""> Subtlety |
| <img src="https://wow.zamimg.com/images/wow/icons/large/classicon_shaman.jpg" width="28" height="28" alt=""> | **Shaman** | <img src="https://wow.zamimg.com/images/wow/icons/medium/spell_nature_lightning.jpg" width="18" height="18" alt=""> Elemental&emsp;<img src="https://wow.zamimg.com/images/wow/icons/medium/spell_nature_lightningshield.jpg" width="18" height="18" alt=""> Enhancement&emsp;<img src="https://wow.zamimg.com/images/wow/icons/medium/spell_nature_magicimmunity.jpg" width="18" height="18" alt=""> Restoration |
| <img src="https://wow.zamimg.com/images/wow/icons/large/classicon_warlock.jpg" width="28" height="28" alt=""> | **Warlock** | <img src="https://wow.zamimg.com/images/wow/icons/medium/spell_shadow_deathcoil.jpg" width="18" height="18" alt=""> Affliction&emsp;<img src="https://wow.zamimg.com/images/wow/icons/medium/spell_shadow_metamorphosis.jpg" width="18" height="18" alt=""> Demonology&emsp;<img src="https://wow.zamimg.com/images/wow/icons/medium/spell_shadow_rainoffire.jpg" width="18" height="18" alt=""> Destruction |
| <img src="https://wow.zamimg.com/images/wow/icons/large/classicon_warrior.jpg" width="28" height="28" alt=""> | **Warrior** | <img src="https://wow.zamimg.com/images/wow/icons/medium/ability_warrior_savageblow.jpg" width="18" height="18" alt=""> Arms&emsp;<img src="https://wow.zamimg.com/images/wow/icons/medium/ability_warrior_innerrage.jpg" width="18" height="18" alt=""> Fury&emsp;<img src="https://wow.zamimg.com/images/wow/icons/medium/ability_warrior_defensivestance.jpg" width="18" height="18" alt=""> Protection |

## How it works

<picture>
  <source media="(prefers-color-scheme: dark)" srcset=".github/assets/pipeline-dark.svg">
  <img alt="A request is prepared, passes the coverage gate and is simulated; unsupported input is refused with the reason" src=".github/assets/pipeline-light.svg" width="100%">
</picture>

1. **Prepare.** The request becomes a full character: gear, stats, buffs, talents, spells and
   the rotation to play.
2. **Check.** The coverage gate refuses anything the engine cannot simulate faithfully, with a
   reason, rather than return a wrong number.
3. **Simulate.** The fight runs thousands of times and the results are averaged into DPS (or
   HPS for healers), plus a timeline and combat log of one fight.

## How it is checked

Each mechanic is tested against reference results or the game's own numbers: client data,
tooltips and combat logs. More than 1,800 tests run on every pull request.
[docs/mechanics.md](docs/mechanics.md) records the mechanics checked against game data and
where the engine departs from the reference on purpose.

## Quick start

```sh
git clone https://github.com/sage3648/mythicsim-forever-engine.git
cd mythicsim-forever-engine
cargo test --locked
cargo run --locked --release -- sim --infile fixtures/mage/prepared-v2/frost-reference.prepared.json
```

`sim` runs a fight and prints the result as JSON. `check` with the same arguments lists
anything in the input the engine does not support.

## Rotation presets

Every rotation MythicSim runs is in [`presets/`](presets/README.md), one APL file per rotation.
To propose a better one, open a pull request against its file.

## Repository layout

| Path | Contents |
| --- | --- |
| `src/prepare` | Building a character from a request |
| `src/engine` | Coverage gate and orchestration |
| `src/core`, `src/mechanics` | Fight runtime and shared combat rules |
| `src/classes/<class>` | Class spells, talents and specs |
| `tests`, `fixtures` | Tests and reference inputs and results |
| `presets` | Rotation presets |
| `tools` | Routing, comparison and validation scripts |
| `docs` | Design notes; start with the [contributor guide](docs/contributor-guide.md) |

## Contribute

See [CONTRIBUTING.md](CONTRIBUTING.md) for the checks to run. Open work is on the
[contributor board](https://github.com/sage3648/mythicsim-forever-engine/issues/25), and
questions go to the [MythicSim Discord](https://discord.gg/9c3EnKJcDK).

## License

MIT. Combat rules and RNG derive from [wowsims Forever](https://github.com/ElliotWood/Forever);
see [NOTICE.md](NOTICE.md) and [LICENSE](LICENSE). Not affiliated with Blizzard Entertainment or
the WoW Forever team.
