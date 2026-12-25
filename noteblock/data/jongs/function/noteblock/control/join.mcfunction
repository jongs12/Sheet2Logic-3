execute if entity @s[tag=jongs.noteblock.listening] run return run tellraw @s {"text":"이미 음악 채널에 참여하고 있습니다.","color":"dark_red"}
tellraw @s {"text":"음악 채널에 참여했습니다.","color":"yellow"}
return run tag @s add jongs.noteblock.listening