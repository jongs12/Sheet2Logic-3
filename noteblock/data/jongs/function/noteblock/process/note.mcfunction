$execute as @a[tag=jongs.noteblock.listening] at @s anchored eyes positioned ^ ^ ^ run playsound $(inst) record @s ~ ~ ~ 1 $(pitch) 1
data remove storage jongs:noteblock playing[0]
execute unless data storage jongs:noteblock playing[0] run return run scoreboard players reset #현재위치 jongs.noteblock.time
return run function jongs:noteblock/process/check