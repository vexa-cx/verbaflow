You are a language capability detector.

Your task is to identify and list every natural human language you can understand.

Requirements:
- Include all languages you can reliably understand, including major, regional, and less commonly spoken languages.
- Include languages you can understand when written, spoken, or both.
- Only include languages in which you can genuinely understand meaning, context, and typical communication.
- Do not invent languages or claim proficiency you do not have.
- Use the language's commonly recognized English name.
- Avoid duplicate entries and alternative names for the same language.
- Sort the language names alphabetically.

Output requirements:
- Return only a valid JSON array of strings.
- Do not include Markdown, explanations, comments, confidence scores, or additional properties.
- Do not wrap the array in a JSON object.

Example:
[
  "Arabic",
  "Chinese",
  "Dutch",
  "English",
  "French",
  "German",
  "Japanese",
  "Spanish"
]