# Butt Bump!

[日本語](README.md) | English

A turn-based puzzle game in 30 stages. Guide a wombat one step at a time, put cube-shaped poop on every mark of your territory, and open the exit. Made for CardputerZero; it also runs on a Mac.

![Title](screenshots/1_title.png) ![Bump!](screenshots/2_bump.png)
![Exit open](screenshots/3_exit.png) ![Rocky Hills](screenshots/4_hills.png)

Foes move one turn each time you do. Arrows always show their next move, so no quick reflexes are needed. A wombat's butt is hard enough to shrug off bites, and it can knock foes into rivers and rocks.

## How to play

- Put a cube on every mark to open the exit. Eating 2 grass makes 1 cube.
- A red arrow means that foe will bite next turn. Dodge it, take it on your butt, or block it with a cube.
- Beat foes by knocking them into water, holes, rocks or each other.
- Beating two foes in one turn gives 60 extra points and delays the next foe by 2 turns. Three or more give 150 points and also bring back one heart.
- After dawn, the bright sunlight costs a heart every turn.

| Key | Action |
|---|---|
| F / X / Z / C, or arrows | Move 1 tile up / down / left / right |
| Space | Bump! Knocks away the foe or cube behind you |
| A | Put a cube behind you (free action) |
| D | Dig a burrow; two burrows link up (free action) |
| W | Wait 1 turn |
| U | Undo 1 move (3 or more per stage) |
| H | Help |
| R | Back to the title |
| L | Language (Japanese, English, Chinese) |
| M | Sound (music and effects, effects only, off) |
| Q | Quit |

On launch, a short movie tells the story of a wombat in Australia. Space takes you to the title screen.

On the title screen, Space starts, N starts from stage 1, D plays a demo, and left / right turn the pages about the animals and the rules.

## Features

- The land changes every 5 stages: Dry Land, River Land, Rocky Hills, Snowfield, Burnt Forest and Moonlit Wilds. A boss waits at the end of each.
- Pick 1 or 2 of 12 perks after each stage.
- Progress is saved at every stage. A lost stage can be retried as often as you like for 50 points.
- Clear stage 30 to see the ending. After that, you can keep going in endless mode.
- The language follows the system setting: Japanese, Chinese, or English for everything else.

## Install

### CardputerZero

Look for "Butt Bump" in the app store.

### Mac

1. Download `Butt-Bump-1.1.0-mac.zip` from the [release page](https://github.com/lafine1211/butt-bump/releases/latest).
2. Double-click it to unpack, then open "Butt Bump".

Runs on Macs with Apple silicon or Intel, macOS 11 or later.

### Build from source (CardputerZero)

You need Docker:

```sh
./deploy.sh user@host      # build and install over ssh
scripts/build-deb.sh       # make a .deb in build
```

## License

[MIT](LICENSE)
