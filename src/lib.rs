//! Entry point for the Run command declared in rudiment.template.json.
use hyprzero_rudiment_sdk::prelude::*;

struct Program;

impl Rudiment for Program {
    fn new(_hypr: &Hypr) -> Self {
        Self
    }

    fn command(&mut self, command: &Command, _hypr: &Hypr) -> Result<Json> {
        match command.id.as_str() {
            "run" => Ok(Json::from("Ready")),
            id => Err(Error::failed(format!("Unknown command {id}"))),
        }
    }
}

rudiment!(Program);
