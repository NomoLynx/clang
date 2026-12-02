use std::fmt::Display;

use pest::iterators::Pair;
use rust_macro::*;

use crate::languages::clang::basic_value::BasicValue;
use crate::languages::clang::clang_asm_code_gen::CodeGenContext;
use crate::languages::clang::clang_pest::{Rule, UnaryOperator};
use crate::languages::clang::traits::ASTItemTrait;
use crate::languages::clang::{ASTItem, CLangError, CLangItem};
use crate::languages::clang::clang_types::CLangTypes;
use crate::languages::clang::tanry_expression::*;
use crate::languages::clang::post_operator::*;
use core_utils::debug::*;
use core_utils::string::*;

#[derive(Debug, Clone, PartialEq, Eq, Accessors, GetMut)]
pub struct Atom {
    unary_op : Option<UnaryOperator>,
    post_op : Option<PostOperator>,
    item : Box<AtomItem>,
    ast_item : ASTItem,
}

impl Atom {
    fn parse_c90_integer_literal(raw: &str) -> Result<BasicValue, CLangError> {
        let trimmed = raw.trim();
        let (is_neg, rest) = if let Some(r) = trimmed.strip_prefix('-') {
            (true, r)
        } else if let Some(r) = trimmed.strip_prefix('+') {
            (false, r)
        } else {
            (false, trimmed)
        };

        let core = rest.trim_end_matches(|c: char| matches!(c, 'u' | 'U' | 'l' | 'L'));
        let suffix = &rest[core.len()..];
        let has_u = suffix.chars().any(|c| c == 'u' || c == 'U');
        let has_l = suffix.chars().any(|c| c == 'l' || c == 'L');

        let (radix, digits) = if let Some(d) = core.strip_prefix("0x").or_else(|| core.strip_prefix("0X")) {
            (16u32, d)
        } else if let Some(d) = core.strip_prefix("0b").or_else(|| core.strip_prefix("0B")) {
            (2u32, d)
        } else if let Some(d) = core.strip_prefix("0o").or_else(|| core.strip_prefix("0O")) {
            (8u32, d)
        } else if core.len() > 1 && core.starts_with('0') {
            (8u32, &core[1..])
        } else {
            (10u32, core)
        };

        let clean_digits: String = digits.chars().filter(|c| *c != '_').collect();
        if clean_digits.is_empty() {
            return Err(CLangError::ParsingError(file!().to_string(), line!() as usize));
        }
        let mag = u128::from_str_radix(&clean_digits, radix)
            .map_err(|_| CLangError::ParsingError(file!().to_string(), line!() as usize))?;

        if is_neg {
            let i32_min_mag = (i32::MAX as u128) + 1;
            let i64_min_mag = (i64::MAX as u128) + 1;
            if !has_u && !has_l && mag <= i32_min_mag {
                let v = if mag == i32_min_mag { i32::MIN } else { -(mag as i32) };
                return Ok(BasicValue::Int32(v));
            }
            if !has_u && mag <= i64_min_mag {
                let v = if mag == i64_min_mag { i64::MIN } else { -(mag as i64) };
                return Ok(BasicValue::Int64(v));
            }
            if has_u && !has_l && mag <= u32::MAX as u128 {
                return Ok(BasicValue::UInt32((mag as u32).wrapping_neg()));
            }
            if mag <= u64::MAX as u128 {
                return Ok(BasicValue::UInt64((mag as u64).wrapping_neg()));
            }
            return Err(CLangError::ParsingError(file!().to_string(), line!() as usize));
        }

        match (has_u, has_l) {
            (true, true) => {
                if mag <= u64::MAX as u128 {
                    Ok(BasicValue::UInt64(mag as u64))
                } else {
                    Err(CLangError::ParsingError(file!().to_string(), line!() as usize))
                }
            }
            (true, false) => {
                if mag <= u32::MAX as u128 {
                    Ok(BasicValue::UInt32(mag as u32))
                } else if mag <= u64::MAX as u128 {
                    Ok(BasicValue::UInt64(mag as u64))
                } else {
                    Err(CLangError::ParsingError(file!().to_string(), line!() as usize))
                }
            }
            (false, true) => {
                if mag <= i64::MAX as u128 {
                    Ok(BasicValue::Int64(mag as i64))
                } else if mag <= u64::MAX as u128 {
                    Ok(BasicValue::UInt64(mag as u64))
                } else {
                    Err(CLangError::ParsingError(file!().to_string(), line!() as usize))
                }
            }
            (false, false) => {
                if radix == 10 {
                    if mag <= i32::MAX as u128 {
                        Ok(BasicValue::Int32(mag as i32))
                    } else if mag <= i64::MAX as u128 {
                        Ok(BasicValue::Int64(mag as i64))
                    } else if mag <= u64::MAX as u128 {
                        Ok(BasicValue::UInt64(mag as u64))
                    } else {
                        Err(CLangError::ParsingError(file!().to_string(), line!() as usize))
                    }
                } else if mag <= i32::MAX as u128 {
                    Ok(BasicValue::Int32(mag as i32))
                } else if mag <= u32::MAX as u128 {
                    Ok(BasicValue::UInt32(mag as u32))
                } else if mag <= i64::MAX as u128 {
                    Ok(BasicValue::Int64(mag as i64))
                } else if mag <= u64::MAX as u128 {
                    Ok(BasicValue::UInt64(mag as u64))
                } else {
                    Err(CLangError::ParsingError(file!().to_string(), line!() as usize))
                }
            }
        }
    }

    fn parse_c90_float_literal(raw: &str) -> Result<BasicValue, CLangError> {
        let trimmed = raw.trim();
        if trimmed.eq_ignore_ascii_case("NaN") {
            return Ok(BasicValue::Float32(f32::NAN));
        }
        if trimmed.eq_ignore_ascii_case("Inf") || trimmed.eq_ignore_ascii_case("+Inf") {
            return Ok(BasicValue::Float32(f32::INFINITY));
        }
        if trimmed.eq_ignore_ascii_case("-Inf") {
            return Ok(BasicValue::Float32(f32::NEG_INFINITY));
        }
        let (core, suffix) = match trimmed.chars().last() {
            Some('f') | Some('F') => (&trimmed[..trimmed.len() - 1], Some('f')),
            Some('l') | Some('L') => (&trimmed[..trimmed.len() - 1], Some('l')),
            _ => (trimmed, None),
        };
        let val_f64: f64 = core.parse()
            .map_err(|_| CLangError::ParsingError(file!().to_string(), line!() as usize))?;
        match suffix {
            Some('l') => Ok(BasicValue::Float64(val_f64)),
            Some('f') | None => Ok(BasicValue::Float32(val_f64 as f32)),
            _ => unreachable!(),
        }
    }

    fn parse_c90_char_literal(raw: &str) -> Result<char, CLangError> {
        if raw.len() < 3 || !raw.starts_with('\'') || !raw.ends_with('\'') {
            return Err(CLangError::ParsingError(file!().to_string(), line!() as usize));
        }
        let inner = &raw[1..raw.len() - 1];
        if let Some(esc) = inner.strip_prefix('\\') {
            let ch = match esc {
                "n" => '\n',
                "r" => '\r',
                "t" => '\t',
                "a" => '\x07',
                "b" => '\x08',
                "f" => '\x0c',
                "v" => '\x0b',
                "\\" => '\\',
                "'" => '\'',
                "\"" => '"',
                "?" => '?',
                _ if esc.starts_with('x') => {
                    let v = u32::from_str_radix(&esc[1..], 16)
                        .map_err(|_| CLangError::ParsingError(file!().to_string(), line!() as usize))?;
                    char::from_u32(v & 0xFF)
                        .ok_or_else(|| CLangError::ParsingError(file!().to_string(), line!() as usize))?
                }
                _ if esc.starts_with('u') || esc.starts_with('U') => {
                    let v = u32::from_str_radix(&esc[1..], 16)
                        .map_err(|_| CLangError::ParsingError(file!().to_string(), line!() as usize))?;
                    char::from_u32(v)
                        .ok_or_else(|| CLangError::ParsingError(file!().to_string(), line!() as usize))?
                }
                _ if esc.chars().all(|c| ('0'..='7').contains(&c)) => {
                    let v = u32::from_str_radix(esc, 8)
                        .map_err(|_| CLangError::ParsingError(file!().to_string(), line!() as usize))?;
                    char::from_u32(v & 0xFF)
                        .ok_or_else(|| CLangError::ParsingError(file!().to_string(), line!() as usize))?
                }
                _ => return Err(CLangError::ParsingError(file!().to_string(), line!() as usize)),
            };
            Ok(ch)
        } else {
            inner.chars().next()
                .ok_or_else(|| CLangError::ParsingError(file!().to_string(), line!() as usize))
        }
    }

    pub fn from_pair(pair:&Pair<Rule>, _context:&mut CodeGenContext) -> Result<Self, CLangError> {
        let ast_item = ASTItem::new(pair.line_col().into());
        match pair.as_rule() {
            Rule::bool_value => {
                let v = BasicValue::from_bool(string_to_bool(pair.as_str()));
                let item = AtomItem::BasicTypeObject(ASTItem::new(pair.line_col().into()), v);
                Ok(Self { unary_op: None, post_op: None, item: Box::new(item), ast_item })
            }
            Rule::integer => {
                let inners = pair.to_owned().into_inner().into_iter().map(|x| (x.as_rule(), x)).collect::<Vec<_>>();
                match inners.as_slice() {
                    [(Rule::unary_op, p), (Rule::bool_value, p1), (Rule::post_op, p2)] => {
                        let unary_op = UnaryOperator::from_pair2(p)?;
                        let post_op = PostOperator::from_string(p2.as_str());
                        let v = BasicValue::from_bool(string_to_bool(p1.as_str()));
                        let item = Box::new(AtomItem::BasicTypeObject(ASTItem::new(p1.line_col().into()), v));
                        Ok(Self { unary_op : Some(unary_op), post_op : Some(post_op), item, ast_item, })
                    }
                    [(Rule::unary_op, p), (Rule::identifier, p1), (Rule::post_op, p2)] => {
                        let unary_op = UnaryOperator::from_pair2(p)?;
                        let post_op = PostOperator::from_string(p2.as_str());
                        let item = Box::new(AtomItem::Id(ASTItem::new(p1.line_col().into()), p1.as_str().to_string()));
                        Ok(Self { unary_op : Some(unary_op), post_op : Some(post_op), item, ast_item, })
                    }
                    [(Rule::signed_integer, p)] |
                    [(Rule::bin_number, p)] |
                    [(Rule::oct_number, p)] |
                    [(Rule::hex_number, p)] => {
                        let int_value = Self::parse_c90_integer_literal(p.as_str())?;
                        let item = AtomItem::BasicTypeObject(ASTItem::new(p.line_col().into()), int_value);
                        Ok(Self { unary_op: None, post_op: None, item: Box::new(item), ast_item })
                    }
                    _ => {
                        error_string(format!("inners = {inners:?} and pair = {pair:?}"));
                        todo!()
                    }
                }
            }
            Rule::float => {
                let float_value = Self::parse_c90_float_literal(pair.as_str())?;
                let item = AtomItem::BasicTypeObject(ASTItem::new(pair.line_col().into()), float_value);
                Ok(Self { unary_op: None, post_op: None, item: Box::new(item), ast_item, })
            }
            Rule::single_character => {
                let ch = Self::parse_c90_char_literal(pair.as_str())?;
                let obj = BasicValue::from_char(ch);
                let item = AtomItem::BasicTypeObject(ASTItem::new(pair.line_col().into()), obj);
                Ok(Self { unary_op : None, post_op : None, item: Box::new(item), ast_item })
            }
            Rule::string => {
                let str = pair.as_str();
                let obj = BasicValue::from_string(str[1..str.len()-1].to_string()); //remove quotes
                let item = AtomItem::BasicTypeObject(ASTItem::new(pair.line_col().into()), obj);
                Ok(Self { unary_op : None, post_op : None, item: Box::new(item), ast_item })
            }
            _ => {
                error_string(format!("pair = {pair:?}"));
                todo!()
            }
        }
    }

    /// get the id value of the item if any
    pub fn get_item_id(&self) -> Option<&String> {
        self.item.get_id_value()
    }

    pub fn has_unary_op(&self) -> bool {
        self.unary_op.is_some()
    }

    pub fn has_post_op(&self) -> bool {
        self.post_op.is_some()
    }

    /// check whether this atom is an addressing operation
    pub fn is_addressing(&self) -> bool {
        if self.get_item_id().is_some() && self.has_unary_op() {
            if let Some(op) = &self.unary_op {
                if *op == UnaryOperator::AddressOf {
                    return true;
                }
            }
        }

        false
    }

    pub fn get_clang_type(&self) -> CLangTypes {
        if self.get_ast_item().get_runtime_type().is_some() {
            return self.get_ast_item().get_runtime_type().unwrap().clone();
        }
        
        let ty = self.item.get_clang_type();
        if self.has_unary_op()
        {
            ty.apply_unary_operator(self.get_unary_op().as_ref().unwrap())
        }
        else {
            return ty;
        }
    }

    pub fn get_composite_definition(&self) -> Option<CLangItem> {
        if self.has_unary_op() || self.has_post_op() {
            return None;
        }

        self.item.get_composite_definition_from_id()
    }

    /// get the string value if any
    /// string value from self's AtomItem (item)
    pub fn get_string_value(&self) -> Option<String> {
        self.item.get_string_value()
    }

    pub fn set_id_value_changed(&mut self, changed:bool) {
        self.item.set_id_value_changed(changed);
    }

    pub fn new_id(id:&str) -> Self {
        Self::new_id_with_ast_items(id, ASTItem::default(), ASTItem::default())
    }

    pub fn new_id_with_ast_items(id:&str, atom_ast_item:ASTItem, atom_item_ast_item:ASTItem) -> Self {
        Self {
            unary_op: None,
            post_op: None,
            item: Box::new(AtomItem::Id(atom_item_ast_item, id.to_string())),
            ast_item: atom_ast_item,
        }
    }

    pub fn new_item(item: AtomItem, atom_ast_item: ASTItem) -> Self {
        Self {
            unary_op: None,
            post_op: None,
            item: Box::new(item),
            ast_item: atom_ast_item,
        }
    }

    pub fn get_children(&mut self) -> Vec<CLangItem> {
        vec![self.item.as_mut().into()]
    }

    pub fn access_children(&mut self, context:&mut CodeGenContext) { 
        self.item.access_children(context);

        context.access_clang_item(CLangItem::Atom(CLangItem::new(self)));
    }
}

impl Display for Atom {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let s = match (self.unary_op.as_ref(), self.post_op.as_ref()) {
            (Some(pre), Some(post)) => format!("{pre} {} {post}", self.item),
            (Some(pre), None) => format!("{pre} {}", self.item),
            (None, Some(post)) => format!("{} {post}", self.item),
            (None, None) => format!("{}", self.item)
        };

        write!(f, "{}", s)
    }
}

impl ASTItemTrait for Atom {
    fn get_ast_item(&self) -> &ASTItem {
        &self.ast_item
    }

    fn get_ast_item_mut(&mut self) -> &mut ASTItem {
        &mut self.ast_item
    }

    fn get_name(&self) -> String {
        format!("Atom({})", self.get_id())
    }

    fn get_id(&self) -> usize {
        self.get_ast_item().get_sequence_id()
    }
}