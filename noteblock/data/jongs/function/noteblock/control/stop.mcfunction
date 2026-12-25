tellraw @a[tag=jongs.noteblock.listening] {"text":"재생이 중단되었습니다.","color":"yellow"}
execute if entity @s[tag=!jongs.noteblock.listening] run tellraw @s {"text":"재생이 중단되었습니다. 현재 음악 채널에 참여 중이 아닙니다.","color":"yellow"}
data modify storage jongs:noteblock playing set value []
return run scoreboard players reset #현재위치 jongs.noteblock.time