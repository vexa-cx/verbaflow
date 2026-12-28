use crate::{Cache, Error, output::VisibleText};
use futures_util::{StreamExt, stream::BoxStream};
use rig::{
    prelude::{MultiTurnStreamItem, StreamingResult},
    streaming::{Item, StreamEvent},
};

/// Generated text in order. Use [`crate::StreamExt::next`] to read each fragment.
pub type TranslationStream<'a> = BoxStream<'a, Result<String, Error>>;

pub(super) fn text_only(
    mut events: StreamingResult,
    cache: &Cache,
    key: Vec<u8>,
) -> TranslationStream<'_> {
    async_stream::try_stream! {
        let mut visible = VisibleText::default();
        let mut emitted = 0;
        let mut received_text = false;
        while let Some(event) = events.next().await {
            match event? {
                MultiTurnStreamItem::StreamAssistantItem(Item::Event(
                    StreamEvent::Text { text, .. }
                )) if !text.is_empty() => {
                    received_text = true;
                    visible.push(&text);
                    let ready = visible.ready();
                    if ready.len() > emitted {
                        let fragment = ready[emitted..].to_owned();
                        emitted = ready.len();
                        yield fragment;
                    }
                }
                MultiTurnStreamItem::FinalResponse(response) => {
                    // A final-only backend still needs filtering. Otherwise use
                    // the very same visible bytes that went to the caller.
                    if !received_text {
                        visible.push(&response.output());
                    }
                    let output = visible.finish()?;
                    cache.add(key, &output)?;
                    if emitted < output.len() {
                        yield output[emitted..].to_owned();
                    }
                    return;
                }
                _ => {}
            }
        }
        Err(Error::TranslateError("stream ended before the final response".into()))?;
    }
    .boxed()
}
