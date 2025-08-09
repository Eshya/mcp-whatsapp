use std::io::{Read, Write};
use byteorder::{BigEndian, ReadBytesExt, WriteBytesExt};
use errors::*;

#[derive(Debug, Clone)]
pub enum NodeContent {
    Binary(Vec<u8>),
    String(String),
    List(Vec<Node>),
}

#[derive(Debug, Clone)]
pub struct Node {
    pub description: String,
    pub attributes: Vec<(String, NodeContent)>,
    pub content: Option<NodeContent>,
}

impl Node {
    pub fn new(description: String) -> Node {
        Node {
            description,
            attributes: Vec::new(),
            content: None,
        }
    }

    pub fn with_content(mut self, content: NodeContent) -> Node {
        self.content = Some(content);
        self
    }

    pub fn with_attribute(mut self, key: String, value: NodeContent) -> Node {
        self.attributes.push((key, value));
        self
    }

    pub fn into_jid(self) -> Result<Jid> {
        if self.description != "jid" {
            return Err("not a jid node".into());
        }

        let content = self.content.ok_or("jid node has no content")?;
        let jid_string = match content {
            NodeContent::String(s) => s,
            _ => return Err("jid content is not a string".into()),
        };

        Jid::from_str(&jid_string)
    }

    pub fn take_attribute(&mut self, key: &'static str) -> Result<NodeContent> {
        let index = self.attributes.iter().position(|(k, _)| k == key)
            .ok_or_else(|| format!("missing attribute '{}'", key))?;
        Ok(self.attributes.remove(index).1)
    }

    pub fn get_attribute<'a>(&'a self, key: &'static str) -> Result<&'a NodeContent> {
        self.attributes.iter()
            .find(|(k, _)| k == key)
            .map(|(_, v)| v)
            .ok_or_else(|| format!("missing attribute '{}'", key).into())
    }

    pub fn deserialize(data: &[u8]) -> Result<Node> {
        let mut cursor = std::io::Cursor::new(data);
        Self::deserialize_stream(&mut cursor)
    }

    fn deserialize_stream(stream: &mut dyn Read) -> Result<Node> {
        let tag = stream.read_u8()?;
        let description_length = (tag & 0x3f) as usize;
        let description = read_string(description_length, stream)?;

        let mut node = Node::new(description);

        // Read attributes
        let attributes_count = read_list_size(tag, stream)?;
        for _ in 0..attributes_count {
            let key = read_string(stream.read_u8()? as usize, stream)?;
            let value = read_node_content(stream.read_u8()?, stream)?;
            node.attributes.push((key, value));
        }

        // Read content
        let content_tag = stream.read_u8()?;
        if content_tag != 0 {
            node.content = Some(read_node_content(content_tag, stream)?);
        }

        Ok(node)
    }

    fn serialize_stream(self, stream: &mut dyn Write) -> Result<()> {
        let description_bytes = self.description.as_bytes();
        let tag = 0x80 | (description_bytes.len() as u8);
        stream.write_u8(tag)?;
        stream.write_all(description_bytes)?;

        // Write attributes
        write_list_size(self.attributes.len() as u16, stream)?;
        for (key, value) in self.attributes {
            stream.write_u8(key.len() as u8)?;
            stream.write_all(key.as_bytes())?;
            write_node_content(value, stream)?;
        }

        // Write content
        if let Some(content) = self.content {
            write_node_content(content, stream)?;
        } else {
            stream.write_u8(0)?;
        }

        Ok(())
    }
}

fn read_list_size(tag: u8, stream: &mut dyn Read) -> Result<u16> {
    if (tag & 0x40) != 0 {
        stream.read_u16::<BigEndian>()
    } else {
        Ok(0)
    }.map_err(Error::from)
}

fn write_list_size(size: u16, stream: &mut dyn Write) -> Result<()> {
    if size > 0 {
        stream.write_u16::<BigEndian>(size)?;
    }
    Ok(())
}

fn read_list(tag: u8, stream: &mut dyn Read) -> Result<Vec<Node>> {
    let size = read_list_size(tag, stream)?;
    let mut list = Vec::new();
    for _ in 0..size {
        list.push(Node::deserialize_stream(stream)?);
    }
    Ok(list)
}

fn write_list(list: Vec<Node>, stream: &mut dyn Write) -> Result<()> {
    write_list_size(list.len() as u16, stream)?;
    for node in list {
        node.serialize_stream(stream)?;
    }
    Ok(())
}

fn nibble_to_char(nibble: u8) -> Result<char> {
    match nibble {
        0..=9 => Ok((b'0' + nibble) as char),
        10..=15 => Ok((b'a' + nibble - 10) as char),
        _ => Err("invalid nibble".into()),
    }
}

fn char_to_nibble(c: char) -> Result<u8> {
    match c {
        '0'..='9' => Ok(c as u8 - b'0'),
        'a'..='f' => Ok(c as u8 - b'a' + 10),
        'A'..='F' => Ok(c as u8 - b'A' + 10),
        _ => Err("invalid hex character".into()),
    }
}

fn read_string(length: usize, stream: &mut dyn Read) -> Result<String> {
    let mut buffer = vec![0u8; length];
    stream.read_exact(&mut buffer)?;
    String::from_utf8(buffer).map_err(|e| Error::Custom(format!("invalid utf8: {}", e)))
}

fn read_node_content(tag: u8, stream: &mut dyn Read) -> Result<NodeContent> {
    match tag {
        0x00 => Ok(NodeContent::String(String::new())),
        0x01..=0x7f => {
            let length = tag as usize;
            let content = read_string(length, stream)?;
            Ok(NodeContent::String(content))
        }
        0x80..=0x9f => {
            let length = (tag & 0x1f) as usize;
            let mut buffer = vec![0u8; length];
            stream.read_exact(&mut buffer)?;
            Ok(NodeContent::Binary(buffer))
        }
        0xa0..=0xbf => {
            let length = (tag & 0x1f) as usize;
            let mut buffer = vec![0u8; length];
            stream.read_exact(&mut buffer)?;
            let hex_string = buffer.iter()
                .map(|&b| format!("{:02x}", b))
                .collect::<String>();
            Ok(NodeContent::String(hex_string))
        }
        0xc0..=0xdf => {
            let length = (tag & 0x1f) as usize;
            let mut buffer = vec![0u8; length];
            stream.read_exact(&mut buffer)?;
            let string = String::from_utf8(buffer)
                .map_err(|e| Error::Custom(format!("invalid utf8: {}", e)))?;
            Ok(NodeContent::String(string))
        }
        0xe0..=0xff => {
            let length = (tag & 0x1f) as usize;
            let mut buffer = vec![0u8; length];
            stream.read_exact(&mut buffer)?;
            let string = String::from_utf8(buffer)
                .map_err(|e| Error::Custom(format!("invalid utf8: {}", e)))?;
            Ok(NodeContent::String(string))
        }
    }
}

fn write_node_binary(binary: &[u8], stream: &mut dyn Write) -> Result<()> {
    if binary.len() <= 0x1f {
        stream.write_u8(0x80 | binary.len() as u8)?;
    } else {
        stream.write_u8(0x80 | 0x1f)?;
        stream.write_u8(binary.len() as u8)?;
    }
    stream.write_all(binary)?;
    Ok(())
}

fn write_node_content(content: NodeContent, stream: &mut dyn Write) -> Result<()> {
    match content {
        NodeContent::Binary(binary) => write_node_binary(&binary, stream),
        NodeContent::String(string) => {
            if string.is_empty() {
                stream.write_u8(0x00)?;
            } else if string.len() <= 0x7f {
                stream.write_u8(string.len() as u8)?;
            } else {
                stream.write_u8(0x7f)?;
                stream.write_u8(string.len() as u8)?;
            }
            stream.write_all(string.as_bytes())?;
            Ok(())
        }
        NodeContent::List(list) => {
            stream.write_u8(0xf8)?;
            write_list(list, stream)
        }
    }
}

impl FromStr for Jid {
    type Err = Error;

    fn from_str(jid: &str) -> Result<Jid> {
        let at = jid.find('@').ok_or("jid missing @")?;
        let (id, suffix) = jid.split_at(at);
        
        let is_group = match suffix {
            "@c.us" => false,
            "@g.us" => true,
            "@s.whatsapp.net" => false,
            "@broadcast" => false,
            _ => return Err("invalid suffix".into()),
        };

        Ok(Jid {
            id: id.to_string(),
            is_group,
        })
    }
}

fn from_node_pair(id: String, suffix: &str) -> Result<Jid> {
    let is_group = match suffix {
        "@c.us" => false,
        "@g.us" => true,
        "@s.whatsapp.net" => false,
        "@broadcast" => false,
        _ => return Err("invalid suffix".into()),
    };

    Ok(Jid { id, is_group })
}
