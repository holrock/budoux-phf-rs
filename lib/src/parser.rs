use crate::model::{Model, ScoreMap};
#[cfg(feature = "ja")]
use crate::model_ja;
#[cfg(feature = "ja_knbc")]
use crate::model_ja_knbc;
#[cfg(feature = "ja_v0_6")]
use crate::model_ja_v0_6;
#[cfg(feature = "ja_word")]
use crate::model_ja_word;
#[cfg(feature = "th")]
use crate::model_th;
#[cfg(feature = "th_v0_6")]
use crate::model_th_v0_6;
#[cfg(feature = "zh_hans")]
use crate::model_zh_hans;
#[cfg(feature = "zh_hans_v0_6")]
use crate::model_zh_hans_v0_6;
#[cfg(feature = "zh_hant")]
use crate::model_zh_hant;
#[cfg(feature = "zh_hant_v0_6")]
use crate::model_zh_hant_v0_6;

/// Splits a sentence into semantic chunks using a [`Model`].
pub struct Parser {
    /// The model used for scoring boundaries.
    pub model: Model,
}

impl Parser {
    /// Creates a parser from a custom model.
    pub fn new(model: Model) -> Parser {
        Self { model }
    }

    /// Creates a parser using the bundled Japanese model (BudouX v0.10.4).
    ///
    /// ```
    /// use budoux_phf_rs::Parser;
    ///
    /// let parser = Parser::japanese_parser();
    /// let mut chunks = Vec::new();
    /// parser.parse_with("今日は天気です。", |chunk| chunks.push(chunk));
    /// assert_eq!(chunks, ["今日は", "天気です。"]);
    /// ```
    ///
    /// Requires the `ja` feature, which is on by default.
    #[cfg(feature = "ja")]
    pub fn japanese_parser() -> Parser {
        Parser {
            model: model_ja::new(),
        }
    }
    /// Creates a parser using the bundled Japanese word segmenter model
    /// (BudouX v0.10.4).
    ///
    /// Unlike `Parser::japanese_parser`, which splits a sentence into
    /// phrases, this model splits it into words.
    ///
    /// Requires the `ja_word` feature.
    #[cfg(feature = "ja_word")]
    pub fn japanese_word_parser() -> Parser {
        Parser {
            model: model_ja_word::new(),
        }
    }
    /// Creates a parser using the bundled Japanese (KNBC) model.
    ///
    /// BudouX removed this model after v0.10.0; it is kept here as it was.
    ///
    /// Requires the `ja_knbc` feature.
    #[cfg(feature = "ja_knbc")]
    pub fn japanese_knbc_parser() -> Parser {
        Parser {
            model: model_ja_knbc::new(),
        }
    }
    /// Creates a parser using the bundled Simplified Chinese model
    /// (BudouX v0.10.4).
    ///
    /// Requires the `zh_hans` feature, which is on by default.
    #[cfg(feature = "zh_hans")]
    pub fn simplified_chinese_parser() -> Parser {
        Parser {
            model: model_zh_hans::new(),
        }
    }
    /// Creates a parser using the bundled Traditional Chinese model
    /// (BudouX v0.10.4).
    ///
    /// Requires the `zh_hant` feature, which is on by default.
    #[cfg(feature = "zh_hant")]
    pub fn traditional_chinese_parser() -> Parser {
        Parser {
            model: model_zh_hant::new(),
        }
    }
    /// Creates a parser using the bundled Thai model (BudouX v0.10.4).
    ///
    /// Requires the `th` feature, which is on by default.
    #[cfg(feature = "th")]
    pub fn thai_parser() -> Parser {
        Parser {
            model: model_th::new(),
        }
    }
    /// Creates a parser using the Japanese model of BudouX v0.6.3, which
    /// `Parser::japanese_parser` returned up to 0.1.x of this crate.
    ///
    /// Requires the `ja_v0_6` feature.
    #[cfg(feature = "ja_v0_6")]
    pub fn japanese_v0_6_parser() -> Parser {
        Parser {
            model: model_ja_v0_6::new(),
        }
    }
    /// Creates a parser using the Simplified Chinese model of BudouX v0.6.3,
    /// which `Parser::simplified_chinese_parser` returned up to 0.1.x of
    /// this crate.
    ///
    /// Requires the `zh_hans_v0_6` feature.
    #[cfg(feature = "zh_hans_v0_6")]
    pub fn simplified_chinese_v0_6_parser() -> Parser {
        Parser {
            model: model_zh_hans_v0_6::new(),
        }
    }
    /// Creates a parser using the Traditional Chinese model of BudouX v0.6.3,
    /// which `Parser::traditional_chinese_parser` returned up to 0.1.x of
    /// this crate.
    ///
    /// Requires the `zh_hant_v0_6` feature.
    #[cfg(feature = "zh_hant_v0_6")]
    pub fn traditional_chinese_v0_6_parser() -> Parser {
        Parser {
            model: model_zh_hant_v0_6::new(),
        }
    }
    /// Creates a parser using the Thai model of BudouX v0.6.3, which
    /// `Parser::thai_parser` returned up to 0.1.x of this crate.
    ///
    /// Requires the `th_v0_6` feature.
    #[cfg(feature = "th_v0_6")]
    pub fn thai_v0_6_parser() -> Parser {
        Parser {
            model: model_th_v0_6::new(),
        }
    }

    /// Parses `sentence` and invokes `callback` once for each chunk, in order.
    ///
    /// This allocates nothing, so it is available in `no_std` builds without
    /// the `alloc` feature. An empty `sentence` yields no chunks at all.
    pub fn parse_with<'a, F: FnMut(&'a str)>(&self, sentence: &'a str, mut callback: F) {
        if sentence.is_empty() {
            return;
        }
        let base_score = -(self.model.total_score / 2);

        // Count total chars — needed for boundary checks in scoring.
        let len = sentence.chars().count();

        // Ring buffer (size 8) stores byte positions of consecutive chars.
        // At step i we need indices i-3..=i+3 (span 7), so size 8 avoids
        // any collision when sliding the window forward.
        let mut ring = [0usize; 8];
        let mut ring_count = 0usize;
        let mut char_iter = sentence.char_indices();

        // Pre-load first min(8, len) char byte positions.
        while ring_count < 8 {
            if let Some((byte_pos, _)) = char_iter.next() {
                ring[ring_count] = byte_pos;
                ring_count += 1;
            } else {
                break;
            }
        }

        let mut start_byte = 0usize;

        for i in 1..len {
            // Ensure chars up to i+3 are loaded into the ring.
            while ring_count <= i + 3 && ring_count < len {
                if let Some((byte_pos, _)) = char_iter.next() {
                    ring[ring_count % 8] = byte_pos;
                    ring_count += 1;
                } else {
                    break;
                }
            }

            let ci = |j: usize| ring[j % 8];

            let mut score = base_score;
            if i > 2 {
                score += Self::score(self.model.uw1, &sentence[ci(i - 3)..ci(i - 2)]);
            }
            if i > 1 {
                score += Self::score(self.model.uw2, &sentence[ci(i - 2)..ci(i - 1)]);
            }
            score += Self::score(self.model.uw3, &sentence[ci(i - 1)..ci(i)]);

            if i == len - 1 {
                score += Self::score(self.model.uw4, &sentence[ci(i)..]);
            } else {
                score += Self::score(self.model.uw4, &sentence[ci(i)..ci(i + 1)]);
            }
            if i < len - 1 {
                if i + 1 >= len - 1 {
                    score += Self::score(self.model.uw5, &sentence[ci(i + 1)..]);
                } else {
                    score += Self::score(self.model.uw5, &sentence[ci(i + 1)..ci(i + 2)]);
                }
            }
            if i + 2 < len {
                if i + 3 >= len {
                    score += Self::score(self.model.uw6, &sentence[ci(i + 2)..]);
                } else {
                    score += Self::score(self.model.uw6, &sentence[ci(i + 2)..ci(i + 3)]);
                }
            }

            if i > 1 {
                score += Self::score(self.model.bw1, &sentence[ci(i - 2)..ci(i)]);
            }
            if i >= len - 1 {
                score += Self::score(self.model.bw2, &sentence[ci(i - 1)..]);
            } else {
                score += Self::score(self.model.bw2, &sentence[ci(i - 1)..ci(i + 1)]);
            }
            if i < len - 1 {
                if i >= len - 2 {
                    score += Self::score(self.model.bw3, &sentence[ci(i)..]);
                } else {
                    score += Self::score(self.model.bw3, &sentence[ci(i)..ci(i + 2)]);
                }
            }

            if i > 2 {
                score += Self::score(self.model.tw1, &sentence[ci(i - 3)..ci(i)]);
            }
            if i > 1 {
                if i + 1 >= len {
                    score += Self::score(self.model.tw2, &sentence[ci(i - 2)..]);
                } else {
                    score += Self::score(self.model.tw2, &sentence[ci(i - 2)..ci(i + 1)]);
                }
            }
            if i + 1 < len {
                if i + 2 >= len {
                    score += Self::score(self.model.tw3, &sentence[ci(i - 1)..]);
                } else {
                    score += Self::score(self.model.tw3, &sentence[ci(i - 1)..ci(i + 2)]);
                }
            }
            if i + 2 < len {
                if i + 3 >= len {
                    score += Self::score(self.model.tw4, &sentence[ci(i)..]);
                } else {
                    score += Self::score(self.model.tw4, &sentence[ci(i)..ci(i + 3)]);
                }
            }

            if score > 0 {
                callback(&sentence[start_byte..ci(i)]);
                start_byte = ci(i);
            }
        }
        callback(&sentence[start_byte..]);
    }

    /// Parses `sentence` and returns its chunks as slices of the input.
    ///
    /// Requires the `alloc` (or `std`) feature. An empty `sentence` yields an
    /// empty `Vec`.
    #[cfg(feature = "alloc")]
    pub fn parse<'a>(&self, sentence: &'a str) -> alloc::vec::Vec<&'a str> {
        let mut chunks = alloc::vec::Vec::new();
        self.parse_with(sentence, |s| chunks.push(s));
        chunks
    }

    fn score(map: &ScoreMap, s: &str) -> i32 {
        *map.get(s).unwrap_or(&0) as i32
    }
}

#[cfg(test)]
mod tests_parse_with {
    use super::*;

    fn check(parser: &Parser, input: &str, expected: &[&str]) {
        let mut idx = 0;
        parser.parse_with(input, |chunk| {
            assert_eq!(chunk, expected[idx], "chunk {idx} mismatch for {input:?}");
            idx += 1;
        });
        assert_eq!(idx, expected.len(), "chunk count mismatch for {input:?}");
    }

    #[cfg(feature = "ja")]
    #[test]
    fn test_parse_with_japanese() {
        let p = Parser::japanese_parser();
        check(
            &p,
            "今日はとても良い天気です。",
            &["今日は", "とても", "良い", "天気です。"],
        );
        check(&p, "雀の宿", &["雀の", "宿"]);
        check(&p, "", &[]);
    }

    #[cfg(feature = "ja")]
    #[test]
    fn test_parse_with_short_input() {
        let p = Parser::japanese_parser();
        check(&p, "あ", &["あ"]);
        check(&p, "今日", &["今日"]);
        check(&p, "ab", &["ab"]);
        check(&p, "雀の宿", &["雀の", "宿"]);
    }

    // TW2/TW3/TW4 apply to the last boundaries of a sentence too; dropping
    // them there changes where the sentence is split. Each input below ends
    // inside the window of the feature it is listed under, and that feature
    // decides its last boundary.
    #[cfg(feature = "ja")]
    #[test]
    fn test_parse_with_sentence_end() {
        let p = Parser::japanese_parser();
        // TW2
        check(&p, "気に入", &["気に入"]);
        check(&p, "からし", &["から", "し"]);
        // TW3
        check(&p, "のよう", &["のよう"]);
        check(&p, "すこと", &["す", "こと"]);
        // TW4
        check(&p, "方ようや", &["方", "ようや"]);
        check(&p, "明け方ようや", &["明け方", "ようや"]);
        check(&p, "ご利用ありが", &["ご利用", "ありが"]);
    }

    #[cfg(feature = "ja_word")]
    #[test]
    fn test_parse_with_sentence_end_word() {
        let p = Parser::japanese_word_parser();
        // TW2
        check(&p, "そのま", &["そのま"]);
        check(&p, "小さな", &["小さな"]);
        // TW3
        check(&p, "たとおり", &["た", "とおり"]);
        check(&p, "したとおり", &["し", "た", "とおり"]);
        // TW4
        check(&p, "くいかな", &["く", "いか", "な"]);
        check(&p, "わせくださ", &["わせ", "くださ"]);
    }

    #[cfg(feature = "ja_v0_6")]
    #[test]
    fn test_parse_with_sentence_end_v0_6() {
        let p = Parser::japanese_v0_6_parser();
        check(&p, "来ていた。", &["来て", "いた。"]);
        check(&p, "もう来ていた。", &["もう", "来て", "いた。"]);
        check(
            &p,
            "駒子はもう来ていた。",
            &["駒子は", "もう", "来て", "いた。"],
        );
    }

    #[cfg(feature = "ja_word")]
    #[test]
    fn test_parse_with_japanese_word() {
        let p = Parser::japanese_word_parser();
        check(
            &p,
            "今日はとても良い天気です。",
            &["今日", "は", "とても", "良い", "天気", "です", "。"],
        );
    }

    // The sentences below are split differently by the current models and
    // the `_v0_6` ones, so each pair of tests also proves that a constructor
    // returns the model it is named after.
    #[cfg(feature = "zh_hans")]
    #[test]
    fn test_parse_with_zh_hans() {
        let p = Parser::simplified_chinese_parser();
        check(&p, "今天是晴天。", &["今天", "是", "晴天。"]);
        check(
            &p,
            "我们的使命是整合全球信息，供大众使用，让人人受益。",
            &[
                "我们",
                "的",
                "使命",
                "是",
                "整合",
                "全球",
                "信息，",
                "供",
                "大众",
                "使用，",
                "让",
                "人人",
                "受益。",
            ],
        );
    }

    #[cfg(feature = "zh_hans_v0_6")]
    #[test]
    fn test_parse_with_zh_hans_v0_6() {
        let p = Parser::simplified_chinese_v0_6_parser();
        check(
            &p,
            "我们的使命是整合全球信息，供大众使用，让人人受益。",
            &[
                "我们",
                "的",
                "使命",
                "是",
                "整合",
                "全球",
                "信息，",
                "供",
                "大众",
                "使用，",
                "让",
                "人",
                "人",
                "受益。",
            ],
        );
    }

    #[cfg(feature = "zh_hant")]
    #[test]
    fn test_parse_with_zh_hant() {
        let p = Parser::traditional_chinese_parser();
        check(&p, "今天是晴天。", &["今天", "是", "晴天。"]);
        check(
            &p,
            "我們的使命是匯整全球資訊，供大眾使用，使人人受惠。",
            &[
                "我們",
                "的",
                "使命",
                "是",
                "匯整",
                "全球",
                "資訊，",
                "供",
                "大眾",
                "使用，",
                "使",
                "人人",
                "受惠。",
            ],
        );
    }

    #[cfg(feature = "zh_hant_v0_6")]
    #[test]
    fn test_parse_with_zh_hant_v0_6() {
        let p = Parser::traditional_chinese_v0_6_parser();
        check(
            &p,
            "我們的使命是匯整全球資訊，供大眾使用，使人人受惠。",
            &[
                "我們",
                "的",
                "使命",
                "是",
                "匯整",
                "全球",
                "資訊，",
                "供",
                "大眾",
                "使用，",
                "使",
                "人",
                "人",
                "受惠。",
            ],
        );
    }

    #[cfg(feature = "th")]
    #[test]
    fn test_parse_with_thai() {
        let p = Parser::thai_parser();
        check(&p, "วันนี้อากาศดี", &["วัน", "นี้", "อากาศ", "ดี"]);
        check(
            &p,
            "วันนี้อากาศดีมากเราไปเดินเล่นที่สวนสาธารณะกันเถอะ",
            &[
                "วัน",
                "นี้",
                "อากาศ",
                "ดี",
                "มาก",
                "เรา",
                "ไป",
                "เดิน",
                "เล่น",
                "ที่",
                "สวน",
                "สาธาร",
                "ณะ",
                "กัน",
                "เถอะ",
            ],
        );
    }

    #[cfg(feature = "th_v0_6")]
    #[test]
    fn test_parse_with_thai_v0_6() {
        let p = Parser::thai_v0_6_parser();
        check(
            &p,
            "วันนี้อากาศดีมากเราไปเดินเล่นที่สวนสาธารณะกันเถอะ",
            &[
                "วัน",
                "นี้",
                "อากาศ",
                "ดี",
                "มาก",
                "เรา",
                "ไป",
                "เดิน",
                "เล่น",
                "ที่",
                "สวน",
                "สาธารณะ",
                "กัน",
                "เถอะ",
            ],
        );
    }

    #[test]
    fn test_parse_with_custom_model() {
        use crate::model::ScoreMap;
        static F: ScoreMap = ::phf::Map {
            key: 0,
            disps: &[],
            entries: &[],
        };
        let model = crate::model::Model {
            total_score: 0,
            uw1: &F,
            uw2: &F,
            uw3: &F,
            uw4: &F,
            uw5: &F,
            uw6: &F,
            bw1: &F,
            bw2: &F,
            bw3: &F,
            tw1: &F,
            tw2: &F,
            tw3: &F,
            tw4: &F,
        };
        check(
            &Parser::new(model),
            "今日は天気です。",
            &["今日は天気です。"],
        );
    }
}

#[cfg(all(test, feature = "alloc"))]
mod tests {
    use super::*;
    use alloc::vec;
    #[cfg(any(feature = "ja", feature = "ja_v0_6"))]
    use alloc::vec::Vec;

    #[cfg(any(feature = "ja", feature = "ja_v0_6"))]
    fn check_segmented(p: &Parser, td: &[&str]) {
        for d in td {
            let expect: Vec<_> = d.split("▁").collect();
            let input = d.replace("▁", "");
            assert_eq!(p.parse(&input), expect);
        }
    }

    // BudouX v0.10.4's `tests/quality/ja.tsv`.
    #[cfg(feature = "ja")]
    #[test]
    fn test_parse() {
        let td = [
            "今日は▁とても▁良い▁天気です。",
            "これ以上▁利用する▁場合は▁教えてください。",
            "食器は▁そのまま▁入れて▁大丈夫です。",
            "ダウンロード▁ありがとう▁ございます。",
            "ご利用▁ありがとう▁ございました。",
            "要点を▁まとめる▁必要が▁ある。",
            "目指すのは▁あらゆる▁人に▁便利な▁ソフトウェア",
            "商品が▁まもなく▁到着します。",
            "プロジェクトが▁ようやく▁日の▁目を▁見る。",
            "明け方に▁ようやく▁目覚めると、",
            "明け方▁ようやく▁目覚めると、",
            "これは▁たまたま▁見つけた▁宝物",
            "歩いていて▁たまたま▁目に▁入った▁光景",
            "あなたの▁意図した▁とおりに▁情報を▁伝える。",
            "あの▁イーハトーヴォの▁すきとおった▁風、▁夏でも▁底に▁冷たさを▁もつ▁青い▁そら、▁うつくしい▁森で▁飾られた▁モリーオ市、▁郊外の▁ぎらぎら▁ひかる▁草の▁波。",
            "購入された▁お客様のみ▁入れます。",
            "購入された▁お客様のみ▁入場できます。",
            "パワーのみ▁有効だ",
            "小さな▁つぶや▁空気中の▁ちり",
            "光が▁どんどん▁空▁いっぱいに▁広がる",
            "太陽の▁位置が▁ちがうから",
            "太陽が▁しずむころに▁帰る",
            "多すぎると▁うまく▁いかない",
            "世界の▁子どもの▁命や▁権利",
            "「ふだん▁どおり」を▁保つ",
            "おもちゃや▁遊びに▁使える",
            "コントロールできない▁ほど▁感情移入してしまう",
            "いつも▁甘えがちに▁なる",
            "存在が▁浮かび▁上がった。",
            "ご不明な▁点が▁ございましたら、▁お気軽に▁お問い合わせ▁ください。",
            "いよいよ▁はじまる▁決戦だ。",
            "彼の▁才能は▁もはや▁誰にも▁否定できない▁領域に▁達している。",
            "「こんにちは」と▁いう▁言葉には▁人と▁人を▁つなぐ▁不思議な▁力が▁ある。",
            "Adobe Illustratorとは?▁デザイン・レイアウトの▁決定版",
            "『バクマン。』に▁影響を▁受け、▁漫画家を▁目指す",
            "[動画で▁見る]▁魚眼レンズで▁撮影したような▁動画を▁作成する▁方法",
            "電子サインの▁法的な▁効力は？",
            "おでかけに▁ピッタリ",
            "両方の▁いいとこどり",
            "日本へ▁ようこそ",
            "パスキーへ▁ようこそ",
            "なぞなぞ",
            "面白い▁なぞなぞを▁出す",
            "もしもし、▁聞こえますか",
            "日にちを▁決める",
            "固有名詞の▁表記",
            "読みにくい",
            "一般社団法人の▁会員",
            "おおよその▁目安",
            "結果に▁当てはめる",
            "比較演算子を▁使う",
        ];
        check_segmented(&Parser::japanese_parser(), &td);
    }

    #[cfg(feature = "ja_v0_6")]
    #[test]
    fn test_parse_v0_6() {
        let td = [
            "今日は▁とても▁良い▁天気です。",
            "abcdefg の▁使命は、▁世界中の▁情報を▁整理し、▁世界中の▁人が▁アクセスできて▁使えるように▁する▁ことです。",
            "これ以上▁利用する▁場合は▁教えてください。",
            "食器は▁そのまま▁入れて▁大丈夫です。",
            "ダウンロード▁ありがとう▁ございます。",
            "ご利用▁ありがとう▁ございました。",
            "要点を▁まとめる▁必要が▁ある。",
            "目指すのは▁あらゆる▁人に▁便利な▁ソフトウェア",
            "商品が▁まもなく▁到着します。",
            "プロジェクトが▁ようやく▁日の▁目を▁見る。",
            "明け方に▁ようやく▁目覚めると、",
            "明け方▁ようやく▁目覚めると、",
            "これは▁たまたま▁見つけた▁宝物",
            "歩いていて▁たまたま▁目に▁入った▁光景",
            "あなたの▁意図した▁とおりに▁情報を▁伝える。",
            "あの▁イーハトーヴォの▁すきとおった▁風、▁夏でも▁底に▁冷たさを▁もつ▁青い▁そら、▁うつくしい▁森で▁飾られた▁モリーオ市、▁郊外の▁ぎらぎら▁ひかる▁草の▁波。",
            "購入された▁お客様のみ▁入れます。",
            "購入された▁お客様のみ▁入場できます。",
            "パワーのみ▁有効だ",
            "小さな▁つぶや▁空気中の▁ちり",
            "光が▁どんどん▁空▁いっぱいに▁広がる",
            "太陽の▁位置が▁ちがうから",
            "太陽が▁しずむころに▁帰る",
            "多すぎると▁うまく▁いかない",
            "世界の▁子どもの▁命や▁権利",
            "「ふだん▁どおり」を▁保つ",
            "おもちゃや▁遊びに▁使える",
            "コントロールできない▁ほど▁感情移入してしまう",
            "いつも▁甘えがちに▁なる",
            "存在が▁浮かび▁上がった。",
            "雀の▁宿",
        ];
        check_segmented(&Parser::japanese_v0_6_parser(), &td);
    }

    #[cfg(feature = "zh_hans")]
    #[test]
    fn test_parser_zh_hans() {
        let parser_zh_hans = Parser::simplified_chinese_parser();
        let r = parser_zh_hans.parse("今天是晴天。");
        assert_eq!(r, vec!["今天", "是", "晴天。"]);
    }

    #[cfg(feature = "zh_hant")]
    #[test]
    fn test_parser_zh_hant() {
        let parser_zh_hant = Parser::traditional_chinese_parser();
        let r = parser_zh_hant.parse("今天是晴天。");
        assert_eq!(r, vec!["今天", "是", "晴天。"]);
    }

    #[cfg(feature = "th")]
    #[test]
    fn test_parser_th() {
        let parser_th = Parser::thai_parser();
        let r = parser_th.parse("วันนี้อากาศดี");
        assert_eq!(r, vec!["วัน", "นี้", "อากาศ", "ดี"]);
    }

    #[test]
    fn test_custom_model() {
        use crate::model::ScoreMap;
        static F: ScoreMap = ::phf::Map {
            key: 0,
            disps: &[],
            entries: &[],
        };
        let model = Model {
            total_score: 0,
            uw1: &F,
            uw2: &F,
            uw3: &F,
            uw4: &F,
            uw5: &F,
            uw6: &F,
            bw1: &F,
            bw2: &F,
            bw3: &F,
            tw1: &F,
            tw2: &F,
            tw3: &F,
            tw4: &F,
        };
        let parser = Parser::new(model);
        let r = parser.parse("今日は天気です。");
        assert_eq!(r, vec!["今日は天気です。"]);
    }
}
