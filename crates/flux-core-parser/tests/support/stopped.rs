use flux_core_judge::{Cut, Seen, Stops, pieces};
use flux_core_parser::{Batch, Cleared, Found, NotWhole, OscEnd, Parser, Pushes, Sink};

struct Nobody;

impl Sink for Nobody {}

fn seen(found: Found, parser: &Parser) -> Seen {
    match found {
        Found::Osc(ended) => Seen::Osc {
            payload: parser.osc().parts().collect::<Vec<_>>().join(&b';'),
            ended_by_bell: ended == OscEnd::Bell,
        },
        Found::OscNotWhole(NotWhole::TooLong) => Seen::OscTooLong,
        Found::OscNotWhole(NotWhole::TooManyParts) => Seen::OscTooManyParts,
        Found::Cleared(Cleared::Screen) => Seen::ClearedScreen,
        Found::Cleared(Cleared::Scrollback) => Seen::ClearedScrollback,
        Found::Reset => Seen::Reset,
        Found::ScreenAsked => Seen::ScreenAsked,
        Found::Batch(Batch::Began) => Seen::BatchBegan,
        Found::Batch(Batch::Ended) => Seen::BatchEnded,
        Found::MayAnswer => Seen::MayAnswer,
        Found::MayPush(Pushes::Rows(rows)) => Seen::PushesRows(rows),
        Found::MayPush(Pushes::Screen) => Seen::PushesScreen,
        Found::MayPush(Pushes::Characters(times)) => Seen::PushesCharacters(times),
        Found::ErasedBelow(draw) => {
            Seen::ErasedBelow(draw.map(|draw| (draw.up, draw.under_a_line)))
        }
        Found::Up => Seen::Up,
        Found::AskedItsName => Seen::AskedItsName,
    }
}

// Where the core's parser stops in these bytes, cut this way, and
// what it finds at each stop, in the stand-in's words.
pub(crate) fn stopped(bytes: &[u8], cut: Cut) -> Stops {
    let short = stopped_by(Parser::new(), bytes, cut);
    assert_eq!(
        stopped_by(Parser::table_only(), bytes, cut),
        short,
        "the table and the short way differ"
    );
    short
}

fn stopped_by(mut parser: Parser, bytes: &[u8], cut: Cut) -> Stops {
    let mut stops = Vec::new();
    let mut at = 0;
    for read in pieces(bytes, cut) {
        let mut rest = read;
        while !rest.is_empty() {
            let Ok(step) = parser.next(rest, &mut Nobody) else {
                panic!("a stop was left unapplied");
            };
            assert!(
                step.read > 0,
                "no byte was read: the reader would never end"
            );
            at += step.read;
            if step.stopped {
                stops.push((
                    at,
                    parser
                        .found()
                        .iter()
                        .map(|found| seen(*found, &parser))
                        .collect(),
                ));
            }
            assert_eq!(
                parser.next(&[], &mut Nobody).is_err(),
                step.stopped,
                "a `next` over a stop"
            );
            parser.apply(&mut Nobody);
            rest = rest.get(step.read..).unwrap_or_default();
        }
    }
    Stops {
        stops,
        rang: parser.rang(),
    }
}
