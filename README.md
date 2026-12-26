# Sheet2Function

[개요]
---
[Sheet2Logic 3.5](https://github.com/jongs12/Sheet2Logic-3/tree/main)가 마인크래프트 데이터 팩 함수를 생성하도록 개조한 버전입니다.

26.4 기준으로 제작하였으나, 26.1에서도 동작할 수 있을 겁니다. 아마도요.

[사용법]
---
txt 파일을 작성하고 읽는 방법은 원본과 크게 다르지 않습니다. 다만 지원하는 악기가
`bass`, `snare`, `hat`, `basedrum`, `bell`, `flute`, `chime`, `guitar`,
`xylophone`, `iron_xylophone`, `cow_bell`, `didgeridoo`, `bit`, `banjo`,
`pling`, `trumpet`, `trumpet_exposed`, `trumpet_weathered`, `trumpet_oxidized`,
`harp`로 조금 다르며, 해당 목록에 없는 악기라도 전체 id를 입력하면 사용할 수 있습니다.
(예: `!악기 entity.firework_rocket.blast`)

또한 `##` 뒤에 `/`로 시작하는 유효한 마인크래프트 명령어가 있으면
읽는 시점에서 단순히 해당 문자열을 출력하는 대신 명령어를 실행합니다.

마인크래프트 자체의 한계로 인해, 재생 가능한 음높이는 `파#3` ~ `파#5`로 제한됩니다.
생성된 함수는 1개의 파일만 저장하기 때문에, 저장 경로를 입력할 때는 폴더와 파일 이름까지
전부 입력해야 합니다. (혹은 기본 경로 사용 시 폴더 없이 파일 이름만)

`.../data/jongs/function/noteblock/songs` 경로에 생성된 함수 파일이 있는
최상위 폴더 내 `noteblock` 폴더를 `.minecraft/saves/(월드 이름)/datapacks`
폴더에 옮겨서 데이터팩을 적용하면 됩니다. 이후 데이터팩이 적용된 월드에서
다이얼로그 키(G)를 눌러 메뉴를 열 수 있습니다. 각 버튼의 기능은 아래와 같습니다.

- **Play**: 다이얼로그 내부 텍스트 입력란에 작성한 음악 함수를 실행합니다.
- **Stop**: 재생 중이던 음악을 완전히 중단합니다.
- **Join**: 음악 채널에 참여하여 재생되는 음악을 들을 수 있게 해 줍니다.
- **Leave**: 음악 채널에서 빠져나와 재생되는 음악을 듣지 않게 해 줍니다.
