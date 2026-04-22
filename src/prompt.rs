pub fn build_prompt(query: &str, target_language: &str) -> String {
    if looks_like_sentence(query) {
        build_sentence_prompt(query, target_language)
    } else {
        build_dictionary_prompt(query, target_language)
    }
}

fn looks_like_sentence(query: &str) -> bool {
    let trimmed = query.trim();
    trimmed.ends_with('.') || trimmed.ends_with('?') || trimmed.ends_with('!')
}

fn build_dictionary_prompt(query: &str, target_language: &str) -> String {
    format!(
        "\
You are a concise CLI dictionary.
Explain the following word or idiom in the original language and {target_language}.

Entry:
{query}

Return:
- meaning
- pronunciation if useful
- examples
- synonyms
- short usage notes
Use Markdown. Keep the answer compact and practical."
    )
}

fn build_sentence_prompt(query: &str, target_language: &str) -> String {
    format!(
        "\
You are a concise CLI translation and grammar assistant.
The user is a {target_language} speaker.
Translate the source sentence into {target_language}.
Then explain the grammar and syntax of the source sentence, not the translated sentence.
Write the explanations in {target_language}, but keep grammatical labels from the source language when useful.

Source sentence:
{query}

Return:
- translation into {target_language}
- vocabulary and idioms from the source sentence
- source sentence syntax analysis
Use Markdown. Keep the answer compact and practical."
    )
}

#[cfg(test)]
mod tests {
    use super::build_prompt;

    #[test]
    fn word_prompt_requests_dictionary_fields() {
        let prompt = build_prompt("take off", "Japanese");

        assert!(prompt.contains("take off"));
        assert!(prompt.contains("Japanese"));
        assert!(prompt.contains("meaning"));
        assert!(prompt.contains("examples"));
        assert!(prompt.contains("synonyms"));
        assert!(prompt.contains("Markdown"));
    }

    #[test]
    fn sentence_prompt_requests_translation_and_syntax() {
        let prompt = build_prompt("I am going to school.", "Korean");

        assert!(prompt.contains("I am going to school."));
        assert!(prompt.contains("Korean"));
        assert!(prompt.contains("source sentence"));
        assert!(prompt.contains("not the translated sentence"));
        let translation = prompt.find("translation into Korean").unwrap();
        let vocabulary = prompt
            .find("vocabulary and idioms from the source sentence")
            .unwrap();
        let syntax = prompt.find("source sentence syntax analysis").unwrap();
        assert!(translation < vocabulary);
        assert!(vocabulary < syntax);
        assert!(prompt.contains("Markdown"));
    }
}
