use std::fmt::{Display, Formatter};

use pest::iterators::Pair;

use crate::languages::clang::traits::*;
use crate::languages::clang::clang_asm_code_gen::code_gen_context::CodeGenContext;
use crate::languages::clang::clang_error::CLangError;
use crate::languages::clang::clang_types::CLangTypes;
use crate::languages::clang::clang_pest::*;
use crate::languages::clang::{ASTItem, CLangItem, constant_expression::*, tanry_expression::{Expression, TanryExpression}};
use crate::languages::clang::clang_pest::TypeName;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SizeOfExpression {
    ConstantExpression(ASTItem, ConstantExpression),
    TypeName(ASTItem, TypeName),
    CastExpression(ASTItem, CastExpression),
}

impl SizeOfExpression {
    pub fn from_pair(pair: &Pair<Rule>, context:&mut CodeGenContext) -> Result<Self, CLangError> {
        assert_eq!(pair.as_rule(), Rule::sizeof_expression); //ensure it is Rule::assignment_expression

        let ast_item = ASTItem::new(pair.line_col().into());
        let inner_pairs = pair.to_owned().into_inner().collect::<Vec<Pair<Rule>>>();
        let pairs = inner_pairs.into_iter().map(|x| (x.as_rule(), x)).collect::<Vec<_>>();
        
        match pairs.as_slice() {
            [(Rule::SIZEOF, _), (Rule::constant_expression, p)] => {
                let r = ConstantExpression::from_pair(p, context)?;
                Ok(Self::ConstantExpression(ast_item, r))
            }
            [(Rule::SIZEOF, _), (Rule::sizeof_operand_expr, p)] => {
                let atom_pair = p.to_owned().into_inner().next().ok_or(CLangError::ParsingConversionError)?;
                let inner_loc = ASTItem::new(atom_pair.line_col().into());
                let expr = Expression::from_pair(&atom_pair, context)?;
                let tanry = TanryExpression::from_expression(expr, inner_loc.clone());
                let const_tanry = ConstantExpression_Tanry::new(tanry, vec![], inner_loc.clone());
                let r = ConstantExpression::Tanry(inner_loc, const_tanry);
                Ok(Self::ConstantExpression(ast_item, r))
            }
            [(Rule::SIZEOF, _), (Rule::type_name, p)] => {
                let r = TypeName::from_pair(p, context)?;
                Ok(Self::TypeName(ast_item, r))
            }
            [(Rule::cast_expression, p)] => {
                let r = CastExpression::from_pair(p, context)?;
                Ok(Self::CastExpression(ast_item, r))
            }
            _ => Err(CLangError::MissingCase(file!().to_string(), line!() as usize, format!("Missed case in SizeOfExpression {pairs:?}"))),
        }
    }

    /// ISO C90 §6.3.3.4: `sizeof` yields `size_t` (`unsigned long` / `UInt64` on RV64 LP64).
    pub fn get_clang_type(&self) -> CLangTypes {
        if self.get_ast_item().get_runtime_type().is_some() {
            return self.get_ast_item().get_runtime_type().unwrap().clone();
        }
        
        CLangTypes::UInt64
    }

    pub fn get_children(&mut self) -> Vec<CLangItem> {
        match self {
            Self::ConstantExpression(_, n) => vec![n.into()],
            Self::TypeName(_, n) => vec![n.into()],
            Self::CastExpression(_, n) => vec![n.into()],
        }
    }

    pub fn access_children(&mut self, context:&mut CodeGenContext) {
        match self {
            Self::ConstantExpression(_, n) => n.access_children(context),
            Self::TypeName(_, n) => n.access_children(context),
            Self::CastExpression(_, n) => n.access_children(context),
        }
    }
}

impl Display for SizeOfExpression {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::ConstantExpression(_, n) => write!(f, "sizeof({})", n),
            Self::TypeName(_, n) => write!(f, "sizeof({})", n),
            Self::CastExpression(_, n) => write!(f, "sizeof({})", n),
        }
    }
}

impl ASTItemTrait for SizeOfExpression {
    fn get_ast_item(&self) -> &ASTItem {
        match self {
            Self::ConstantExpression(n, _) => n,
            Self::TypeName(n, _) => n,
            Self::CastExpression(n, _) => n,
        }
    }

    fn get_ast_item_mut(&mut self) -> &mut ASTItem {
        match self {
            Self::ConstantExpression(n, _) => n,
            Self::TypeName(n, _) => n,
            Self::CastExpression(n, _) => n,
        }
    }

    fn get_name(&self) -> String {
        format!("SizeOfExpr({})", self.get_id())
    }

    fn get_id(&self) -> usize {
        self.get_ast_item().get_sequence_id()
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn c90_sizeof_subexpression_and_ternary_ulong_parse_and_typecheck() {
        let mut ctx = crate::languages::clang::clang_asm_code_gen::CodeGenContext::default();
        let src = "
            unsigned long sub(int a) { return ((0 > a - 2) ? 0 : a - 2) * sizeof(long); }
            int main(void) { int sizeof_ok = 8; return (sub(0) == 0UL && sizeof sizeof_ok == 4UL) ? 42 : 1; }
        ";
        let prog = crate::languages::clang::clang_pest::parse_clang(src, &mut ctx)
            .expect("expected sizeof in sub-expressions and identifier sizeof_ok to parse");
        assert_eq!(prog.get_clang_functions().len(), 2);
    }
}