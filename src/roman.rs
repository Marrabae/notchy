//! Romanisasi lirik tanpa dependency: Hangul (Revised Romanization, per suku kata) dan kana (Hepburn).
//! Kanji/hanzi butuh kamus bacaan sehingga tidak ikut; karakter itu dibiarkan apa adanya.

const INITIAL: [&str; 19] = ["g", "kk", "n", "d", "tt", "r", "m", "b", "pp", "s", "ss", "", "j", "jj", "ch", "k", "t", "p", "h"];
const MEDIAL: [&str; 21] = ["a", "ae", "ya", "yae", "eo", "e", "yeo", "ye", "o", "wa", "wae", "oe", "yo", "u", "wo", "we", "wi", "yu", "eu", "ui", "i"];
const FINAL: [&str; 28] = [
    "", "k", "k", "k", "n", "n", "n", "t", "l", "k", "m", "l", "l", "l", "p", "l", "m", "p", "p", "t", "t", "ng", "t", "t", "k", "t", "p", "t",
];

fn is_kana(c: char) -> bool {
    matches!(c, '\u{3041}'..='\u{3096}' | '\u{30A1}'..='\u{30F6}' | '\u{30FC}')
}

fn is_hangul(c: char) -> bool {
    matches!(c, '\u{AC00}'..='\u{D7A3}')
}

/// Ada huruf Hangul/kana yang bisa dilatinkan?
pub fn needs(text: &str) -> bool {
    text.chars().any(|c| is_hangul(c) || is_kana(c))
}

/// Latinkan satu baris; kembalikan "" kalau tidak ada yang berubah.
pub fn romanize(text: &str) -> String {
    if !needs(text) {
        return String::new();
    }
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::new();
    let mut i = 0;
    let mut geminate = false; // sokuon: gandakan konsonan berikutnya
    while i < chars.len() {
        let c = chars[i];
        if is_hangul(c) {
            let n = c as u32 - 0xAC00;
            out += INITIAL[(n / 588) as usize];
            out += MEDIAL[((n % 588) / 28) as usize];
            out += FINAL[(n % 28) as usize];
            i += 1;
        } else if is_kana(c) {
            let c = to_hira(c);
            if c == 'っ' {
                geminate = true;
                i += 1;
                continue;
            }
            if c == 'ー' {
                geminate = false;
                if let Some(v) = out.chars().last().filter(|v| "aiueo".contains(*v)) {
                    out.push(v);
                }
                i += 1;
                continue;
            }
            // digraf (きゃ, しゅ, ...)
            let small = chars.get(i + 1).map(|&n| to_hira(n)).filter(|n| "ゃゅょぁぃぅぇぉ".contains(*n));
            let (syl, used) = match small.and_then(|s| digraph(c, s)) {
                Some(r) => (r, 2),
                None => (single(c).to_string(), 1),
            };
            if geminate && syl.chars().next().is_some_and(|f| !"aiueon".contains(f)) {
                let f = if syl.starts_with("ch") { 't' } else { syl.chars().next().unwrap() };
                out.push(f);
            }
            geminate = false;
            out += &syl;
            i += used;
        } else {
            geminate = false;
            out.push(c);
            i += 1;
        }
    }
    let out = out.split_whitespace().collect::<Vec<_>>().join(" ");
    if out == text { String::new() } else { out }
}

fn to_hira(c: char) -> char {
    match c {
        '\u{30A1}'..='\u{30F6}' => char::from_u32(c as u32 - 0x60).unwrap_or(c),
        _ => c,
    }
}

fn single(c: char) -> &'static str {
    match c {
        'あ' => "a", 'い' => "i", 'う' => "u", 'え' => "e", 'お' => "o",
        'か' => "ka", 'き' => "ki", 'く' => "ku", 'け' => "ke", 'こ' => "ko",
        'さ' => "sa", 'し' => "shi", 'す' => "su", 'せ' => "se", 'そ' => "so",
        'た' => "ta", 'ち' => "chi", 'つ' => "tsu", 'て' => "te", 'と' => "to",
        'な' => "na", 'に' => "ni", 'ぬ' => "nu", 'ね' => "ne", 'の' => "no",
        'は' => "ha", 'ひ' => "hi", 'ふ' => "fu", 'へ' => "he", 'ほ' => "ho",
        'ま' => "ma", 'み' => "mi", 'む' => "mu", 'め' => "me", 'も' => "mo",
        'や' => "ya", 'ゆ' => "yu", 'よ' => "yo",
        'ら' => "ra", 'り' => "ri", 'る' => "ru", 'れ' => "re", 'ろ' => "ro",
        'わ' => "wa", 'ゐ' => "i", 'ゑ' => "e", 'を' => "o", 'ん' => "n",
        'が' => "ga", 'ぎ' => "gi", 'ぐ' => "gu", 'げ' => "ge", 'ご' => "go",
        'ざ' => "za", 'じ' => "ji", 'ず' => "zu", 'ぜ' => "ze", 'ぞ' => "zo",
        'だ' => "da", 'ぢ' => "ji", 'づ' => "zu", 'で' => "de", 'ど' => "do",
        'ば' => "ba", 'び' => "bi", 'ぶ' => "bu", 'べ' => "be", 'ぼ' => "bo",
        'ぱ' => "pa", 'ぴ' => "pi", 'ぷ' => "pu", 'ぺ' => "pe", 'ぽ' => "po",
        'ゔ' => "vu",
        'ぁ' => "a", 'ぃ' => "i", 'ぅ' => "u", 'ぇ' => "e", 'ぉ' => "o",
        'ゃ' => "ya", 'ゅ' => "yu", 'ょ' => "yo",
        _ => "",
    }
}

fn digraph(base: char, small: char) -> Option<String> {
    let row = match base {
        'き' => ["ky", "k"], 'ぎ' => ["gy", "g"], 'し' => ["sh", "sh"], 'じ' => ["j", "j"], 'ち' => ["ch", "ch"],
        'に' => ["ny", "n"], 'ひ' => ["hy", "h"], 'び' => ["by", "b"], 'ぴ' => ["py", "p"], 'み' => ["my", "m"],
        'り' => ["ry", "r"], 'ふ' => ["f", "f"], 'て' => ["ty", "t"], 'で' => ["dy", "d"], 'う' => ["w", "w"],
        'い' => ["y", "y"], 'ゔ' => ["v", "v"],
        _ => return None,
    };
    let (p, y) = (row[0], row[1]);
    // y-row (kya) memakai prefiks "ky"; palatal (sha/ja/cha) cukup konsonan + a/u/o
    let palatal = matches!(base, 'し' | 'じ' | 'ち');
    let v = match small {
        'ゃ' => "a",
        'ゅ' => "u",
        'ょ' => "o",
        'ぁ' => "a",
        'ぃ' => "i",
        'ぅ' => "u",
        'ぇ' => "e",
        'ぉ' => "o",
        _ => return None,
    };
    let pre = if matches!(small, 'ゃ' | 'ゅ' | 'ょ') { if palatal { y } else { p } } else { y };
    Some(format!("{pre}{v}"))
}

#[cfg(test)]
mod tests {
    use super::romanize;

    #[test]
    fn hangul_dan_kana() {
        assert_eq!(romanize("사랑해"), "saranghae");
        assert_eq!(romanize("안녕 하세요"), "annyeong haseyo");
        assert_eq!(romanize("ありがとう"), "arigatou");
        assert_eq!(romanize("きょう がっこう"), "kyou gakkou");
        assert_eq!(romanize("ラーメン"), "raamen");
        assert_eq!(romanize("しゃしん ちゃ"), "shashin cha");
        assert_eq!(romanize("でゅ てぃ"), "dyu ti");
        assert_eq!(romanize("hello"), "");
    }
}
