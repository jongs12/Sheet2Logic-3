execute if entity @s[tag=!jongs.noteblock.listening] run return run tellraw @s {"text":"음악 채널에 참여하고 있지 않습니다.","color":"dark_red"}
tellraw @s {"text":"음악 채널에서 빠져나왔습니다.","color":"yellow"}
return run tag @s remove jongs.noteblock.listening