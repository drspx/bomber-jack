# Bomber Jack

An up-to-10-player party game in the style of *Atomic Bomberman* (1997): bombers drop bombs in a grid arena and the last one standing wins the round.

## Sessions

**Match**:
A series of **Rounds** played until one **Bomber** reaches the wins needed (best-of-N).
_Avoid_: Game

**Round**:
One life of the **Arena**, from spawn until a single **Bomber** is left or a **Draw** is called.

**Draw**:
A **Round** with no winner: the last **Bombers** died within the 0.15 s draw window, or the clock ran out with two or more alive.

**Countdown**:
The 3 s freeze before each **Round** starts, when no **Bomber** can move or act and the round clock is stopped.
_Avoid_: Tie

**Lobby**:
The pre-**Match** screen where **Seats** are filled, settings are chosen and players ready up.

**Seat**:
One of up to 10 player slots in a **Lobby** or **Match**, held by a human at this keyboard, a remote client, or a **Bot**.
_Avoid_: Slot

**Host**:
The window that runs the authoritative simulation for a networked **Match** and plays as P1.
_Avoid_: Server (except for the network endpoint itself)

**Client**:
A window that joins a **Host**, sends input and mirrors the world it is sent.

**Bot**:
A computer-controlled **Bomber** that fills an empty **Seat**.
_Avoid_: AI, CPU

**Autopilot**:
A test mode in which **Bot** logic drives a human **Seat**.

## Arena

**Map**:
A RON file in `assets/maps/` that defines an **Arena**: its layout, **Spawns**, **Animals**, **Theme** and **Power-up** rules.
_Avoid_: Scheme, level

**Arena**:
The tile grid a **Round** is played on, built from a **Map** and surrounded by a one-tile wall ring.
_Avoid_: Board, field

**Theme**:
The tileset an **Arena** is drawn with.

**Hard Block**:
An indestructible tile that blocks movement and **Flames**; **Sudden Death** drops more of them.
_Avoid_: Pillar, wall

**Soft Block**:
A destructible tile that blocks movement, stops a **Flame** and may drop an **Item** when destroyed.
_Avoid_: Crate, box, brick

**Explosive Block**:
A **Soft Block** that explodes with range 2 when destroyed, so it can chain into other **Explosive Blocks**.
_Avoid_: TNT keg, explosive crate

**Spawn**:
A **Bomber**'s start tile, kept clear of **Soft Blocks** in an L shape.

**Sudden Death**:
The late-**Round** phase in which **Hard Blocks** drop in an inward spiral and crush everything they land on.
_Avoid_: Hurry up (the banner, not the phase)

## Bombers and bombs

**Bomber**:
A player character in a **Round**, whatever kind of **Seat** controls it.
_Avoid_: Player (for the character), Jack

**Bomb**:
An explosive a **Bomber** places on its tile; it releases a **Flame** when its fuse runs out.

**Flame**:
The cross-shaped blast of a **Bomb**, which kills **Bombers** and **Animals**, destroys **Soft Blocks** and **Items**, and sets off other **Bombs**.
_Avoid_: Explosion, fire

**Chain Reaction**:
A **Bomb** set off early by another **Bomb**'s **Flame**.

**Stun**:
A short time in which a **Bomber** cannot move, bomb or use its action.

## Items

**Item**:
Anything a **Bomber** picks up from the floor: a **Power-up** or a **Skull**.
_Avoid_: Pickup, drop

**Power-up**:
An **Item** that improves a **Bomber** for the rest of the **Round** (Extra Bomb, Kick, Trigger…).
_Avoid_: Buff, upgrade

**Jackpot**:
A rare **Power-up** that grants ten random **Power-ups** and cures any **Disease**.

**Skull**:
An **Item** that infects its **Bomber** with a **Disease**; the Super Bad Disease **Skull** gives up to three at once.

**Disease**:
A temporary curse on a **Bomber** (Poops, Sloth, Reverse Controls…) that spreads on contact and is cured by any **Power-up**.
_Avoid_: Curse, debuff

## Animals

**Animal**:
A computer-controlled hazard placed by a **Map** that chases **Bombers**; it is killed by **Flames** and does not count toward the win.
_Avoid_: Monster, enemy, NPC

**Dog**:
An **Animal** that bites, causing a **Stun**.

**Gorilla**:
An **Animal** that can climb over **Soft Blocks** and punches, causing a **Stun**.

**Lion**:
An **Animal** that kills a **Bomber** it catches.

**Ghost**:
An **Animal** that kills a **Bomber** it catches; it lives in the Ghost Maze **Map**.
