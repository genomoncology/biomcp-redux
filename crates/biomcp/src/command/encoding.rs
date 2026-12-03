//! Choose one reply representation for its consumer before serialization.
use crate::exit::Status;
use biomcp_types::{ErrorEnvelope, UsageError};
use serde_json::Value;
use std::{ffi::OsString, io};

#[derive(Clone, Copy)]
pub(crate) enum Encoding {
    Json,
    Markdown,
    Mcp,
}

enum Payload {
    Bytes(Vec<u8>),
    Value(Value),
}
pub(crate) struct Outcome {
    payload: Payload,
    pub(crate) status: crate::exit::Status,
    pub(crate) encoding: Encoding,
    pub(crate) diagnostic: Option<String>,
}
impl Outcome {
    pub(crate) fn bytes(&self) -> io::Result<&[u8]> {
        match &self.payload {
            Payload::Bytes(bytes) => Ok(bytes),
            Payload::Value(_) => Err(io::Error::other("MCP reply has no CLI bytes")),
        }
    }
    pub(crate) fn value(&self) -> io::Result<&Value> {
        match &self.payload {
            Payload::Value(value) => Ok(value),
            Payload::Bytes(_) => Err(io::Error::other("CLI reply has no MCP value")),
        }
    }
    pub(crate) fn value_mut(&mut self) -> io::Result<&mut Value> {
        match &mut self.payload {
            Payload::Value(value) => Ok(value),
            Payload::Bytes(_) => Err(io::Error::other("CLI reply has no MCP value")),
        }
    }
}
impl Encoding {
    pub(crate) fn cli(
        root: &clap::Command,
        settings: &crate::config::Settings,
        args: &[OsString],
    ) -> Self {
        let (format, _) = crate::grammar::presentation(root, args).unwrap_or_default();
        Self::from_format(format.or_else(|| crate::config::format(settings)))
    }

    pub(crate) fn from_format(format: Option<crate::grammar::Format>) -> Self {
        match format {
            Some(crate::grammar::Format::Md) => Self::Markdown,
            Some(crate::grammar::Format::Json) | None => Self::Json,
        }
    }
    pub(crate) fn usage(self, error: UsageError) -> io::Result<Outcome> {
        self.usage_with_docs(error, None)
    }

    pub(crate) fn usage_at(
        self,
        error: UsageError,
        root: &crate::grammar::Root,
        args: &[OsString],
    ) -> io::Result<Outcome> {
        let prefer_next = matches!(
            error,
            UsageError::UnknownCommand { .. } | UsageError::Retired(..)
        );
        let mut docs_url = crate::help::argument_documentation(root, args);
        if prefer_next || docs_url.is_none() {
            let next = match &error {
                UsageError::UnknownCommand { next, .. } => Some(next),
                UsageError::Retired(_, next) => next.first(),
                UsageError::Arguments(arguments) => arguments.next.first(),
                _ => None,
            };
            if let Some(step) = next {
                let args: Vec<_> = step
                    .args
                    .iter()
                    .map(|word| OsString::from(&**word))
                    .collect();
                docs_url = crate::help::argument_documentation(root, &args).or(docs_url);
            }
        }
        self.usage_with_docs(error, docs_url)
    }

    pub(super) fn usage_with_docs(
        self,
        mut error: UsageError,
        docs_url: Option<String>,
    ) -> io::Result<Outcome> {
        if matches!(self, Self::Mcp)
            && let biomcp_types::UsageError::Arguments(arguments) = &mut error
        {
            for step in &mut arguments.next {
                // The local source list is a CLI command. MCP exposes the source list as help.
                if matches!(step.args.as_ref(), [verb, leaf] if &**verb == "source" && &**leaf == "list")
                {
                    step.args = ["help".into(), "sources".into()].into();
                }
            }
        }
        let mut reply = ErrorEnvelope::from(error);
        reply.docs_url = docs_url;
        self.error(reply, Status::Usage)
    }

    pub(crate) fn error(self, mut reply: ErrorEnvelope, status: Status) -> io::Result<Outcome> {
        if matches!(self, Self::Markdown) {
            reply.docs_url = None;
        } else {
            reply
                .docs_url
                .get_or_insert_with(|| crate::help::error_documentation(status));
        }
        self.encode(reply, status)
    }

    pub(crate) fn encode(
        self,
        reply: impl serde::Serialize,
        status: crate::exit::Status,
    ) -> io::Result<Outcome> {
        let payload = match self {
            Self::Json => {
                let mut bytes = serde_json::to_vec(&reply)?;
                bytes.push(b'\n');
                Payload::Bytes(bytes)
            }
            Self::Markdown => Payload::Bytes(crate::view::markdown(&serde_json::to_value(reply)?)?),
            Self::Mcp => Payload::Value(serde_json::to_value(reply)?),
        };
        Ok(Outcome {
            payload,
            status,
            encoding: self,
            diagnostic: None,
        })
    }
    pub(crate) fn encode_help(
        self,
        reply: impl serde::Serialize,
        documentation: &str,
    ) -> io::Result<Outcome> {
        let mut outcome = self.encode(reply, crate::exit::Status::Success)?;
        if matches!(self, Self::Markdown)
            && let Payload::Bytes(bytes) = &mut outcome.payload
        {
            bytes.extend_from_slice(format!("\n<{documentation}>\n").as_bytes());
        }
        Ok(outcome)
    }
    pub(crate) fn schema(self, text: &str) -> io::Result<Outcome> {
        let payload = match self {
            Self::Mcp => Payload::Value(serde_json::from_str(text)?),
            Self::Json | Self::Markdown => Payload::Bytes(text.as_bytes().to_vec()),
        };
        Ok(Outcome {
            payload,
            status: crate::exit::Status::Success,
            encoding: self,
            diagnostic: None,
        })
    }
}
