execute store result score #다음위치 jongs.noteblock.time run data get storage jongs:noteblock playing[0].beat 1
execute unless score #현재위치 jongs.noteblock.time >= #다음위치 jongs.noteblock.time run return run scoreboard players add #현재위치 jongs.noteblock.time 1
execute store result score #출력여부 jongs.noteblock.time run data get storage jongs:noteblock playing[0].print 1
execute unless score #출력여부 jongs.noteblock.time matches 0 run return run function jongs:noteblock/process/string with storage jongs:noteblock playing[0]
return run function jongs:noteblock/process/note with storage jongs:noteblock playing[0]