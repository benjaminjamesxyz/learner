// One module per learning domain: lesson/suggest/tutor prompts + core curriculum.
// Each is wired up by a single entry in `crate::domains::Domain::def`; its prompts
// live as text files under `prompts/domains/<id>/`, embedded with include_str!.
pub mod analog_electronics;
pub mod basic_electrical;
pub mod compilers;
pub mod computer_architecture;
pub mod control_systems;
pub mod database_internals;
pub mod digital_electronics;
pub mod dsp_audio;
pub mod embedded;
pub mod ml_systems;
pub mod networking;
pub mod os_internals;
pub mod security_cryptography;
pub mod systems_design;
