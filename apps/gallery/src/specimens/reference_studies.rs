//! Shared studio and gallery sample studies matching upstream `reference-effects.tsx` and
//! `reference-galleries.tsx`.

use ariadyne_ui::ui::SignatureShape;

pub(crate) fn encode_uri_component(input: &str) -> String {
    const HEX: &[u8; 16] = b"0123456789ABCDEF";
    let mut out = String::with_capacity(input.len() + 16);
    for &b in input.as_bytes() {
        let unreserved = b.is_ascii_alphanumeric()
            || matches!(
                b,
                b'-' | b'_' | b'.' | b'!' | b'~' | b'*' | b'\'' | b'(' | b')'
            );
        if unreserved {
            out.push(b as char);
        } else {
            out.push('%');
            out.push(HEX[(b >> 4) as usize] as char);
            out.push(HEX[(b & 0x0f) as usize] as char);
        }
    }
    out
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct StudyImage {
    pub alt: String,
    pub src: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct GalleryStudy {
    pub id: &'static str,
    pub title: &'static str,
    pub alt: String,
    pub description: &'static str,
    pub src: String,
}

const FILLS: [&str; 4] = ["#F5B8DB", "#9AAB63", "#B6CAEB", "#F5D867"];

/// The 6 shape study cards shared by effect specimens.
#[allow(dead_code)]
pub(crate) fn studio_images() -> Vec<StudyImage> {
    SignatureShape::ALL
        .iter()
        .take(6)
        .enumerate()
        .map(|(i, shape)| {
            let name = shape.name();
            let path = shape.path();
            let svg = format!(
                r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 120 150"><rect width="120" height="150" fill="{}"/><path transform="translate(10 25)" d="{path}" fill="#FBF4E6" stroke="#111" stroke-width=".7"/></svg>"##,
                FILLS[i % 4]
            );
            StudyImage {
                alt: format!("{} shape study", name.replace('-', " ")),
                src: format!("data:image/svg+xml,{}", encode_uri_component(&svg)),
            }
        })
        .collect()
}

/// The 6 gallery study cards shared by gallery and transition specimens.
#[allow(dead_code)]
pub(crate) fn gallery_studies() -> Vec<GalleryStudy> {
    const TITLES: [&str; 6] = ["Begin", "Gather", "Remember", "Grow", "Connect", "Return"];
    const DESCRIPTIONS: [&str; 6] = [
        "Every useful thing begins with a little room to explore.",
        "Bring the pieces together and find the next useful step.",
        "Keep the things that matter close enough to return to.",
        "Let a small idea become a dependable daily practice.",
        "Give related thoughts a place to meet.",
        "Pick up the thread exactly where you left it.",
    ];
    SignatureShape::ALL
        .iter()
        .take(6)
        .enumerate()
        .map(|(index, shape)| {
            let name = shape.name();
            let path = shape.path();
            let svg = format!(
                r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 300 400"><rect width="300" height="400" fill="{}"/><path transform="translate(40 90) scale(2.2)" d="{path}" fill="#FBF4E6" stroke="#111" stroke-width=".45"/></svg>"##,
                FILLS[index % 4]
            );
            GalleryStudy {
                id: name,
                title: TITLES[index],
                alt: format!("{} in a printed color field", name.replace('-', " ")),
                description: DESCRIPTIONS[index],
                src: format!("data:image/svg+xml,{}", encode_uri_component(&svg)),
            }
        })
        .collect()
}
