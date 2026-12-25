$tellraw @a[tag=jongs.noteblock.listening] {"text":"$(string)","color":"aqua"}
data remove storage jongs:noteblock playing[0]
execute unless data storage jongs:noteblock playing[0] run return run scoreboard players reset #현재위치 jongs.noteblock.time
return run function jongs:noteblock/process/check