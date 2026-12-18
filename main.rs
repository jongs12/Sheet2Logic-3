use std::{
    cmp::Ordering,
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
};
use encoding_rs::EUC_KR;

const NOTE_NAME: [char; 7] = ['도', '레', '미', '파', '솔', '라', '시'];
const NOTE_CODE: [i64; 7] = [0, 2, 4, 5, 7, 9, 11];
const INST_LIST: [&str; 11] = [
    "piano", "bells", "square", "saw", "bass", "organ", "synth", "chime", "violin", "harp", "drum",
];

#[derive(Debug, Clone)]
enum Action {
    PlayNote {
        pitch: String,
        beat: f64,
        block: usize,
    },
    ChangeBeatPerMinutes {
        beat_per_minutes: f64,
        beat: f64,
    },
    ChangeInst {
        inst: usize,
        beat: f64,
        block: usize,
    },
    Print {
        text: String,
        beat: f64,
    },
    DoNothing {
        beat: f64,
    },
}

impl Action {
    fn beat(&self) -> f64 {
        match self {
            Action::PlayNote { beat, .. }
            | Action::ChangeBeatPerMinutes { beat, .. }
            | Action::ChangeInst { beat, .. }
            | Action::Print { beat, .. }
            | Action::DoNothing { beat } => *beat,
        }
    }

    fn set_beat(&mut self, new_beat: f64) {
        match self {
            Action::PlayNote { beat, .. }
            | Action::ChangeBeatPerMinutes { beat, .. }
            | Action::ChangeInst { beat, .. }
            | Action::Print { beat, .. }
            | Action::DoNothing { beat } => *beat = new_beat,
        }
    }
}

fn main() {
    println!(
        "{}\n|{:^25}|\n|{:^25}|\n|{:^25}|\n|{:^25}|\n|{:^25}|\n{}",
        "-".repeat(27),
        "Sheet2Logic",
        "version 3.5",
        "made by jongs",
        "porting by say_annyeong",
        "porting to Rust",
        "-".repeat(27)
    );
    println!();
    println!("변환할 텍스트 파일이 들어 있는 폴더의 경로를 입력하세요.");
    println!("경로 없이 폴더의 이름만 입력하면 현재 프로그램이 위치한 폴더에서 탐색합니다.");
    println!("대소문자 관계없이 입력 가능하고, 경로에는 /와 \\ 모두 사용 가능합니다.");

    let program_dir = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(Path::to_path_buf))
        .or_else(|| std::env::current_dir().ok())
        .unwrap_or_else(|| PathBuf::from("."));

    let (song_name, text_files_path) = loop {
        println!("{}", "-".repeat(80));
        let Some(input) = read_line_trimmed() else {
            println!("입력을 읽을 수 없습니다. 다시 입력해 주세요.");
            continue;
        };
        let folder_path = resolve_input_path(&input, &program_dir);

        if !folder_path.is_dir() {
            println!("해당 경로의 폴더를 찾을 수 없습니다. 다시 입력해 주세요.");
            continue;
        }

        let entries = match fs::read_dir(&folder_path) {
            Ok(entries) => entries,
            Err(error) => {
                println!("{}", error);
                println!("다시 입력해 주세요.");
                continue;
            }
        };

        let mut text_files_path = Vec::new();
        for entry in entries {
            match entry {
                Ok(entry) => {
                    let path = entry.path();
                    if path.is_file() && has_txt_extension(&path) {
                        text_files_path.push(path);
                    }
                }
                Err(error) => {
                    println!("{}", error);
                    println!("건너뜁니다.");
                }
            }
        }

        if text_files_path.is_empty() {
            println!("해당 경로에 txt 파일이 존재하지 않습니다. 다시 입력해 주세요.");
            continue;
        }

        text_files_path.sort();
        let Some(folder_name) = folder_path.file_name().and_then(|name| name.to_str()) else {
            println!("폴더 이름을 읽을 수 없습니다. 다시 입력해 주세요.");
            continue;
        };
        let song_name: String = folder_name.chars().take(32).collect();
        break (song_name, text_files_path);
    };

    let mut block_num = 0usize;
    let mut prev_name = "<없음>".to_string();
    let mut total_sheet: Vec<Action> = Vec::new();

    for file_path in text_files_path {
        let sheet = match read_text_with_fallback(&file_path) {
            Ok(text) => text,
            Err(error) => {
                println!(
                    "{} 파일은 인코딩을 알 수 없어 건너뜁니다.",
                    file_path.display()
                );
                println!("{}", error);
                println!("파일 저장 시 UTF-8(권장) 또는 ANSI(CP949) 인코딩을 사용하세요.\n");
                continue;
            }
        };

        if sheet.trim().is_empty() {
            println!(
                "폴더 내 {} 파일은 비어 있어 건너뜁니다.",
                file_path.display()
            );
            continue;
        }

        let Some(file_name) = file_path.file_name().and_then(|name| name.to_str()) else {
            println!("파일 이름 읽기 실패: {}", file_path.display());
            continue;
        };
        let without_extension = file_name
            .rsplit_once('.')
            .map(|(name, _)| name)
            .unwrap_or(file_name)
            .trim();
        let prev_file_name = without_extension
            .rsplit_once('-')
            .map(|(name, _)| name.trim())
            .unwrap_or(without_extension)
            .to_string();

        if prev_file_name != prev_name {
            block_num += 1;
            prev_name = prev_file_name;
        }

        let mut beat = 0.0_f64;
        let mut intro = Vec::new();
        let mut loop_component = Vec::new();
        let mut is_looping = false;
        let mut loop_count = 0usize;
        let mut pitch_modifier = 0_i64;
        let mut speed_modifier = 1.0_f64;

        for line in sheet.lines() {
            let words: Vec<&str> = line.split_whitespace().collect();
            if words.is_empty() {
                continue;
            }
            let first_word = words[0];
            let Some(first_char) = first_word.chars().next() else {
                continue;
            };

            if NOTE_NAME.contains(&first_char) {
                let note_pitch_index = NOTE_NAME
                    .iter()
                    .position(|&ch| ch == first_char)
                    .unwrap_or(0);
                let mut note_pitch = NOTE_CODE[note_pitch_index];
                let mut chars = first_word.chars();
                let _ = chars.next();
                if let Some(accidental) = chars.next() {
                    match accidental {
                        '#' => note_pitch += 1,
                        'b' => note_pitch -= 1,
                        _ => {}
                    }
                }
                note_pitch += pitch_modifier;

                let last_char = first_word.chars().last().unwrap_or('4');
                let mut note_octave = last_char.to_string().parse::<i64>().unwrap_or(4);

                while !(0..=11).contains(&note_pitch) {
                    if note_pitch < 0 {
                        note_pitch += 12;
                        note_octave -= 1;
                    } else {
                        note_pitch -= 12;
                        note_octave += 1;
                    }
                }

                let pitch = format!("{}.{:0>2}", note_octave - 1, note_pitch);
                let note_in_range = pitch
                    .parse::<f64>()
                    .map(|value| (0.0..7.0).contains(&value))
                    .unwrap_or(false);
                if note_in_range {
                    let action = Action::PlayNote {
                        pitch,
                        beat,
                        block: block_num,
                    };
                    if is_looping {
                        loop_component.push(action);
                    } else {
                        intro.push(action);
                    }
                }

                if words.len() > 1 {
                    beat += parse_nonnegative(words[1]).unwrap_or(0.0) / speed_modifier;
                }
            } else if let Ok(bpm) = first_word.parse::<f64>() {
                if bpm > 0.0 {
                    let action = Action::ChangeBeatPerMinutes {
                        beat_per_minutes: bpm,
                        beat,
                    };
                    if is_looping {
                        loop_component.push(action);
                    } else {
                        intro.push(action);
                    }
                    if words.len() > 1 {
                        beat += parse_nonnegative(words[1]).unwrap_or(0.0) / speed_modifier;
                    }
                } else if words.len() > 1 {
                    beat += parse_nonnegative(words[1]).unwrap_or(0.0) / speed_modifier;
                }
            } else if first_char == '!' && words.len() > 1 {
                let command = first_word.trim_start_matches('!');
                match command {
                    "반복" if !is_looping => {
                        if let Ok(count) = words[1].parse::<f64>() {
                            if count >= 0.0 && count.is_finite() {
                                is_looping = true;
                                loop_count = count as usize;
                                loop_component.push(Action::DoNothing { beat });
                            }
                        }
                    }
                    "피치" => {
                        if let Ok(value) = words[1].parse::<f64>() {
                            if value.is_finite() {
                                pitch_modifier = value as i64;
                            }
                        }
                    }
                    "속도" => {
                        if let Ok(speed) = words[1].parse::<f64>() {
                            if speed > 0.0 {
                                speed_modifier = speed;
                            }
                        }
                    }
                    "악기" => {
                        let instrument = words[1].to_lowercase();
                        if let Some(inst) = INST_LIST.iter().position(|&name| name == instrument) {
                            let action = Action::ChangeInst {
                                inst,
                                beat,
                                block: block_num,
                            };
                            if is_looping {
                                loop_component.push(action);
                            } else {
                                intro.push(action);
                            }
                        }
                    }
                    _ => {}
                }
            } else if first_char == '#' {
                let mut chars = first_word.chars();
                let _ = chars.next();
                if chars.next() == Some('#') {
                    // Python 원본의 " ".join(line)[2:36].strip() 동작을 재현한다.
                    let joined = words.join(" ");
                    let text: String = joined
                        .chars()
                        .skip(2)
                        .take(34)
                        .collect::<String>()
                        .trim()
                        .to_string();
                    let action = Action::Print { text, beat };
                    if is_looping {
                        loop_component.push(action);
                    } else {
                        intro.push(action);
                    }
                }
            } else if words.len() > 1 {
                beat += parse_nonnegative(words[1]).unwrap_or(0.0) / speed_modifier;
            }
        }

        let had_intro = !intro.is_empty();
        total_sheet.extend(intro);

        if !loop_component.is_empty() {
            let loop_start_beat = loop_component[0].beat();
            let loop_duration = beat - loop_start_beat;
            for _ in 0..loop_count {
                total_sheet.extend(loop_component.iter().cloned());
                for action in &mut loop_component {
                    action.set_beat(action.beat() + loop_duration);
                }
            }
        }

        let total_last_beat = total_sheet.last().map(Action::beat);
        let loop_first_beat = loop_component.first().map(Action::beat);
        if let (Some(last_beat), Some(first_beat)) = (total_last_beat, loop_first_beat) {
            if last_beat < first_beat {
                total_sheet.push(Action::DoNothing { beat: first_beat });
            }
        }
        // intro가 있고 반복이 없을 때 파일의 마지막 박자까지 대기하도록 한다.
        if loop_component.is_empty() && had_intro && total_last_beat.is_some() {
            let last_beat = total_sheet.last().map(Action::beat).unwrap_or(beat);
            if last_beat < beat {
                total_sheet.push(Action::DoNothing { beat });
            }
        }
    }

    total_sheet.sort_by(|a, b| a.beat().partial_cmp(&b.beat()).unwrap_or(Ordering::Equal));
    println!("폴더 읽기 완료");

    let process_0 = format!(
        "setrate 100\nread playing cell1 0\njump 11 notEqual playing 0\nsensor start switch1 @enabled\njump 9 notEqual start 1\nset t1 @time\nwrite t1 cell1 1\nwrite 1 cell1 0\njump 11 always\nprint \"{}\\n\"\njump 20 equal playing 0\ncontrol enabled switch1 0\nread t1 cell1 1\nset t2 @time\nop sub t t2 t1\nop div t t 10\nop idiv t t 1\nop div t t 100\nprint t\nprint \"\\n\"\nprint \"[#2030D0]Made with\"\nprint \"[#FFFF00] Sheet2Logic 3.5\"\nprintflush message1",
        song_name
    );

    let mut current_bpm = 150.0_f64;
    let mut current_beat = 0.0_f64;
    let mut process: Vec<String> = Vec::new();
    let mut page = vec![
        "setrate 100".to_string(),
        "read playing cell1 0".to_string(),
        "jump 1 notEqual playing 1".to_string(),
    ];
    let total_len = total_sheet.len();

    for (index, action) in total_sheet.into_iter().enumerate() {
        let action_beat = action.beat();
        if action_beat > current_beat {
            let wait = 60.0 * (action_beat - current_beat) / current_bpm;
            page.push(format!("wait {}", wait));
            split_page_if_needed(index, total_len, &mut page, &mut process);
            current_beat = action_beat;
        }

        match action {
            Action::PlayNote { pitch, block, .. } => {
                page.push(format!("control config block{} {}", block, pitch));
                split_page_if_needed(index, total_len, &mut page, &mut process);
            }
            Action::ChangeBeatPerMinutes {
                beat_per_minutes, ..
            } => {
                current_bpm = beat_per_minutes;
            }
            Action::ChangeInst { inst, block, .. } => {
                page.push(format!("control color block{} {}", block, inst));
                split_page_if_needed(index, total_len, &mut page, &mut process);
            }
            Action::Print { text, .. } => {
                page.push(format!("print \"{}\"", text));
                split_page_if_needed(index, total_len, &mut page, &mut process);
            }
            Action::DoNothing { .. } => {}
        }
    }

    page.push("write 0 cell1 0".to_string());
    process.push(page.join("\n"));

    println!("프로세서 코드가 작성된 텍스트 파일을 저장할 폴더의 이름 또는 경로를 입력하세요.");
    println!("주의: 입력한 폴더 내에 이름이 같은 파일이 이미 존재할 경우, 기존 파일은 삭제됩니다!");

    loop {
        let Some(input) = read_line_trimmed() else {
            println!("잘못된 입력입니다.");
            continue;
        };
        let output_folder = resolve_input_path(&input, &program_dir);
        let entries = match fs::read_dir(&output_folder) {
            Ok(entries) => entries,
            Err(_) => {
                println!("해당 경로의 폴더를 찾을 수 없습니다. 다시 입력해 주세요.");
                continue;
            }
        };

        println!("{:?} 폴더에 저장합니다.", output_folder);
        let existing_names: Vec<String> = entries
            .filter_map(Result::ok)
            .map(|entry| entry.file_name().to_string_lossy().to_lowercase())
            .collect();
        let target_names: Vec<String> = (0..=process.len())
            .map(|index| format!("page {}.txt", index))
            .collect();
        let duplicates: Vec<String> = target_names
            .iter()
            .filter(|name| {
                existing_names
                    .iter()
                    .any(|existing| existing == &name.to_lowercase())
            })
            .map(|name| name.trim_end_matches(".txt").to_string())
            .collect();

        if !duplicates.is_empty() {
            println!("{} 파일이 덮어씌워집니다.", duplicates.join(", "));
        }
        print!("계속하시겠습니까? (y/n) ");
        let _ = io::stdout().flush();
        let Some(choice) = read_line_trimmed() else {
            println!("잘못된 입력입니다.");
            continue;
        };
        if choice.to_lowercase() != "y" {
            println!("저장이 취소되었습니다. 폴더 이름을 다시 입력해 주세요.");
            continue;
        }

        let page0_path = output_folder.join("page 0.txt");
        if let Err(error) = save_file(&page0_path, &process_0) {
            println!("page 0.txt 저장 실패: {}", error);
            println!("저장할 폴더를 다시 입력해 주세요.");
            continue;
        }

        let mut save_failed = false;
        for (index, current_process) in process.iter().enumerate() {
            let path = output_folder.join(format!("page {}.txt", index + 1));
            if let Err(error) = save_file(&path, current_process) {
                println!("{} 저장 실패: {}", path.display(), error);
                save_failed = true;
            }
        }
        if save_failed {
            println!("일부 파일을 저장하지 못했습니다. 저장 결과를 확인해 주세요.");
            continue;
        }
        break;
    }

    println!("\n성공적으로 저장되었습니다!");
    println!(
        "{}개의 프로세서를 각각 {}개의 노트블록과 메모리에 연결하세요.",
        process.len() + 1,
        block_num
    );
    println!("Enter를 눌러 종료합니다... ");
    let _ = read_line_trimmed();
}

fn read_line_trimmed() -> Option<String> {
    let mut input = String::new();
    match io::stdin().read_line(&mut input) {
        Ok(0) => None,
        Ok(_) => Some(input.trim().to_string()),
        Err(_) => None,
    }
}

fn resolve_input_path(input: &str, program_dir: &Path) -> PathBuf {
    let path = PathBuf::from(input);
    if path.is_absolute() || input.contains('/') || input.contains('\\') {
        path
    } else {
        program_dir.join(path)
    }
}

fn has_txt_extension(path: &Path) -> bool {
    path.extension().and_then(|extension| extension.to_str()) == Some("txt")
}

fn read_text_with_fallback(path: &Path) -> Result<String, String> {
    let bytes = fs::read(path).map_err(|error| error.to_string())?;
    match String::from_utf8(bytes.clone()) {
        Ok(text) => Ok(text),
        Err(_) => {
            let (decoded, _, had_errors) = EUC_KR.decode(&bytes);
            if had_errors {
                Err("UTF-8 및 CP949 디코딩에 실패했습니다.".to_string())
            } else {
                Ok(decoded.into_owned())
            }
        }
    }
}

fn parse_nonnegative(value: &str) -> Option<f64> {
    let number = value.parse::<f64>().ok()?;
    if number < 0.0 { None } else { Some(number) }
}

fn split_page_if_needed(
    index: usize,
    total_len: usize,
    page: &mut Vec<String>,
    process: &mut Vec<String>,
) {
    // Python 원본의 페이지 분할 조건인 == 999를 유지한다.
    if page.len() == 999 && index + 1 < total_len {
        page.push(format!("write {} cell1 0", process.len() + 2));
        process.push(page.join("\n"));
        *page = vec![
            "setrate 100".to_string(),
            "read playing cell1 0".to_string(),
            format!("jump 1 notEqual playing {}", process.len() + 1),
        ];
    }
}

fn save_file(path: &Path, content: &str) -> io::Result<()> {
    fs::write(path, content)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recognizes_only_lowercase_txt_extension_like_python_source() {
        assert!(has_txt_extension(Path::new("song.txt")));
        assert!(!has_txt_extension(Path::new("song.TXT")));
        assert!(!has_txt_extension(Path::new("song.mid")));
    }

    #[test]
    fn parses_nonnegative_values() {
        assert_eq!(parse_nonnegative("0"), Some(0.0));
        assert_eq!(parse_nonnegative("1.5"), Some(1.5));
        assert_eq!(parse_nonnegative("-1"), None);
    }

    #[test]
    fn action_beat_can_be_updated() {
        let mut action = Action::DoNothing { beat: 2.0 };
        action.set_beat(4.0);
        assert_eq!(action.beat(), 4.0);
    }
}