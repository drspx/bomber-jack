; Jungle Ruins: a lion prowls the clearing while two gorillas clamber over the crates
-V,2
-N,Jungle Ruins
-T,jungle
-B,65

; The lion eats anyone it catches. Gorillas climb crates and punch (2 s stun) - a stunned
; bomber is an easy meal. All of them die in flames; bombs block their path.
; 15 columns x 11 rows (# = HardBlock, . = SoftBlock chance, : = SoftBlock, space = Empty)
-R,0,...............
-R,1,.##.##.#.##.##.
-R,2,...::.....::...
-R,3,.#.#:.....:#.#.
-R,4,.#...     ...#.
-R,5,..::#     #::..
-R,6,.#...     ...#.
-R,7,.#.#:.....:#.#.
-R,8,...::.....::...
-R,9,.##.##.#.##.##.
-R,10,...............

; 10 Player Spawns (id, x, y, team)
-S,0,0,0,0
-S,1,14,10,0
-S,2,14,0,0
-S,3,0,10,0
-S,4,6,0,0
-S,5,8,10,0
-S,6,0,5,0
-S,7,14,5,0
-S,8,10,0,0
-S,9,4,10,0

; Lion (x, y): hunts players within 6 tiles and kills on contact
-L,7,5
; Gorillas (x, y): walk on top of crates and punch nearby players (2 s stun)
-G,5,5
-G,9,5

; Power-ups (id, born_with, override, forbid, weight)
-P,0,0,-1,0,10
-P,1,0,-1,0,10
-P,2,0,-1,0,4
-P,3,0,-1,0,5
-P,4,0,-1,0,8
-P,5,0,-1,0,4
-P,6,0,-1,0,4
-P,7,0,-1,0,3
-P,8,0,-1,0,2
-P,9,0,-1,0,2
-P,10,0,-1,0,3
-P,11,0,-1,0,2
-P,12,0,-1,0,3
