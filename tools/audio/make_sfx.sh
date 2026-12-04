#!/usr/bin/env bash
# Regenerates the placeholder sound effects in assets/audio/ (22.05 kHz mono 16-bit WAV).
# Every sound is synthesized from math expressions with ffmpeg's aevalsrc: no samples, no
# ripped game audio. Usage: tools/audio/make_sfx.sh [name...]   (needs ffmpeg on PATH;
# with names, only those sounds are regenerated)
set -euo pipefail
export LC_ALL=C
cd "$(dirname "$0")/../.."
OUT=assets/audio
mkdir -p "$OUT"
RATE=22050
ONLY=" $* "

# make <name> <seconds> <expression> [extra audio filters]
make() {
  local name=$1 dur=$2 expr=$3 filters=${4:-anull}
  [[ "$ONLY" == "  " || "$ONLY" == *" $name "* ]] || return 0
  local fade_start
  fade_start=$(awk "BEGIN { print ($dur > 0.04) ? $dur - 0.03 : 0 }")
  ffmpeg -loglevel error -y \
    -f lavfi -i "aevalsrc=exprs='$expr':s=$RATE:d=$dur" \
    -af "$filters,afade=t=out:st=$fade_start:d=0.03" \
    -ac 1 -c:a pcm_s16le "$OUT/$name.wav"
  echo "  $OUT/$name.wav"
}

NOISE='(2*random(0)-1)'

echo "Generating sound effects:"
make bomb_drop 0.25 "0.8*sin(2*PI*90*t)*exp(-18*t) + 0.3*$NOISE*exp(-45*t)" "lowpass=f=1200"
# Constant-level noise so it loops without a seam; played quietly on each live bomb.
make fuse_hiss 1.0 "0.5*$NOISE*(0.7+0.3*sin(2*PI*23*t))" "highpass=f=2500,lowpass=f=7000"
make explosion 1.1 "0.9*$NOISE*exp(-3.5*t) + 0.6*sin(2*PI*48*t)*exp(-5*t)" "lowpass=f=900,lowpass=f=1400"
make pickup 0.3 "0.45*sin(2*PI*if(lt(t,0.07),880,if(lt(t,0.14),1175,1568))*t)*exp(-4*t)"
make disease 0.7 "0.45*sin(2*PI*(320*t-110*t*t) + 4*sin(2*PI*9*t))*(1-t/0.7)"
make kick 0.15 "0.9*sin(2*PI*170*t)*exp(-28*t) + 0.4*$NOISE*exp(-70*t)" "lowpass=f=2000"
make punch 0.2 "0.8*$NOISE*exp(-22*t) + 0.7*sin(2*PI*120*t)*exp(-22*t)" "lowpass=f=1500"
make throw 0.35 "0.6*$NOISE*sin(PI*t/0.35)" "bandpass=f=1800:width_type=o:w=1.5"
make grab 0.15 "0.35*(sin(2*PI*440*t)+sin(2*PI*660*t))*exp(-18*t)"
make death 0.8 "0.5*sin(2*PI*(820*t-380*t*t))*(1-t/0.8) + 0.15*$NOISE*exp(-8*t)" "lowpass=f=3000"
make wall_drop 0.35 "0.9*sin(2*PI*65*t)*exp(-11*t) + 0.5*$NOISE*exp(-28*t)" "lowpass=f=600"
make hurry_up 1.2 "0.35*sin(2*PI*if(lt(mod(t,0.3),0.15),880,660)*t)*(0.6+0.4*sin(2*PI*20*t))"
make round_win 0.9 "0.4*sin(2*PI*if(lt(t,0.15),523,if(lt(t,0.3),659,if(lt(t,0.45),784,1047)))*t)*if(lt(t,0.45),1,exp(-3*(t-0.45)))"
make draw 0.7 "0.4*sin(2*PI*if(lt(t,0.3),440,330)*t)*if(lt(t,0.3),1,exp(-4*(t-0.3)))"
make click 0.05 "0.5*sin(2*PI*1500*t)*exp(-80*t)"
# Dog: two short growly barks, and a falling yelp when it's blown up.
make bite 0.35 "0.7*sin(2*PI*(260*t+90*sin(2*PI*30*t)))*exp(-14*mod(t,0.16))*lt(t,0.3) + 0.25*$NOISE*exp(-30*mod(t,0.16))" "lowpass=f=1800"
make yelp 0.45 "0.5*sin(2*PI*(1100*t-900*t*t))*(1-t/0.45)" "lowpass=f=3500"
# Jungle: a rumbling lion roar, a gorilla ground-pound thud, and a low groan when either is blown up.
make roar 1.1 "(0.6*sin(2*PI*(110*t+25*sin(2*PI*6*t))) + 0.5*$NOISE*(0.6+0.4*sin(2*PI*35*t)))*sin(PI*t/1.1)" "lowpass=f=900"
make pound 0.4 "0.9*sin(2*PI*55*t)*exp(-9*t) + 0.6*$NOISE*exp(-25*t) + 0.5*sin(2*PI*55*(t-0.12))*exp(-9*(t-0.12))*gte(t,0.12)" "lowpass=f=700"
make groan 0.8 "0.6*sin(2*PI*(180*t-70*t*t) + 2*sin(2*PI*7*t))*(1-t/0.8)" "lowpass=f=1200"
# Jackpot: a fast rising golden arpeggio with a shimmering sparkle tail.
make jackpot 1.2 "0.35*sin(2*PI*if(lt(t,0.08),523,if(lt(t,0.16),659,if(lt(t,0.24),784,if(lt(t,0.32),1047,if(lt(t,0.40),1319,1568)))))*t)*if(lt(t,0.4),1,exp(-2.5*(t-0.4))) + 0.12*sin(2*PI*3136*t)*(0.5+0.5*sin(2*PI*14*t))*gte(t,0.4)*exp(-3*(t-0.4))"
