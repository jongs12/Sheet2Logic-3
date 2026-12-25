$execute store success score #존재여부 jongs.noteblock.time run function jongs:noteblock/songs/$(title)
execute if score #존재여부 jongs.noteblock.time matches 0 run return run tellraw @s {"text":"해당 이름의 파일이 존재하지 않습니다.","color":"dark_red"}
tag @s add jongs.noteblock.listening
$return run tellraw @a[tag=jongs.noteblock.listening] [{"text":"[","color":"yellow"},{"text":"$(title)","color":"light_purple","bold":true},{"text":"] 재생을 시작합니다."}]