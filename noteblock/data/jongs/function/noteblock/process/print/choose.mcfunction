scoreboard players set #실행성공 jongs.noteblock.time 0
execute if score #출력여부 jongs.noteblock.time matches 2 run function jongs:noteblock/process/print/command with storage jongs:noteblock playing[0]
execute if score #실행성공 jongs.noteblock.time matches 0 run function jongs:noteblock/process/print/string with storage jongs:noteblock playing[0]
data remove storage jongs:noteblock playing[0]
execute unless data storage jongs:noteblock playing[0] run return run scoreboard players reset #현재위치 jongs.noteblock.time
return run function jongs:noteblock/process/check