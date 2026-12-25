// Generated from HqlLexer.g4 by ANTLR 4.13.2
#![allow(dead_code)]
#![allow(nonstandard_style)]
#![allow(unused_imports)]
#![allow(unused_variables)]

/*
 * SPDX-License-Identifier: Apache-2.0
 * Copyright Red Hat Inc. and Hibernate Authors
 * Modified for the Rust target: Java-specific code was removed.
 */

use antlr4rust::atn::ATN;
use antlr4rust::char_stream::CharStream;
use antlr4rust::int_stream::IntStream;
use antlr4rust::tree::ParseTree;
use antlr4rust::lexer::{BaseLexer, Lexer, LexerRecog};
use antlr4rust::atn_deserializer::ATNDeserializer;
use antlr4rust::dfa::DFA;
use antlr4rust::lexer_atn_simulator::{LexerATNSimulator, ILexerATNSimulator};
use antlr4rust::PredictionContextCache;
use antlr4rust::recognizer::{Recognizer,Actions};
use antlr4rust::error_listener::ErrorListener;
use antlr4rust::TokenSource;
use antlr4rust::token_factory::{TokenFactory,CommonTokenFactory,TokenAware};
use antlr4rust::token::*;
use antlr4rust::rule_context::{BaseRuleContext,EmptyCustomRuleContext,EmptyContext};
use antlr4rust::parser_rule_context::{ParserRuleContext,BaseParserRuleContext,cast};
use antlr4rust::vocabulary::{Vocabulary,VocabularyImpl};

use antlr4rust::{lazy_static,Tid,TidAble,TidExt};

use std::sync::Arc;
use std::cell::RefCell;
use std::rc::Rc;
use std::marker::PhantomData;
use std::ops::{Deref, DerefMut};


	pub const WS:i32=1; 
	pub const COMMENT:i32=2; 
	pub const INTEGER_LITERAL:i32=3; 
	pub const LONG_LITERAL:i32=4; 
	pub const FLOAT_LITERAL:i32=5; 
	pub const DOUBLE_LITERAL:i32=6; 
	pub const BIG_INTEGER_LITERAL:i32=7; 
	pub const BIG_DECIMAL_LITERAL:i32=8; 
	pub const HEX_LITERAL:i32=9; 
	pub const STRING_LITERAL:i32=10; 
	pub const JAVA_STRING_LITERAL:i32=11; 
	pub const BINARY_LITERAL:i32=12; 
	pub const TIMESTAMP_ESCAPE_START:i32=13; 
	pub const DATE_ESCAPE_START:i32=14; 
	pub const TIME_ESCAPE_START:i32=15; 
	pub const EQUAL:i32=16; 
	pub const NOT_EQUAL:i32=17; 
	pub const GREATER:i32=18; 
	pub const GREATER_EQUAL:i32=19; 
	pub const LESS:i32=20; 
	pub const LESS_EQUAL:i32=21; 
	pub const COMMA:i32=22; 
	pub const DOT:i32=23; 
	pub const LEFT_PAREN:i32=24; 
	pub const RIGHT_PAREN:i32=25; 
	pub const LEFT_BRACKET:i32=26; 
	pub const RIGHT_BRACKET:i32=27; 
	pub const LEFT_BRACE:i32=28; 
	pub const RIGHT_BRACE:i32=29; 
	pub const PLUS:i32=30; 
	pub const MINUS:i32=31; 
	pub const ASTERISK:i32=32; 
	pub const SLASH:i32=33; 
	pub const PERCENT_OP:i32=34; 
	pub const AMPERSAND:i32=35; 
	pub const SEMICOLON:i32=36; 
	pub const COLON:i32=37; 
	pub const PIPE:i32=38; 
	pub const DOUBLE_PIPE:i32=39; 
	pub const QUESTION_MARK:i32=40; 
	pub const ARROW:i32=41; 
	pub const ID:i32=42; 
	pub const VERSION:i32=43; 
	pub const VERSIONED:i32=44; 
	pub const NATURALID:i32=45; 
	pub const FK:i32=46; 
	pub const ABSENT:i32=47; 
	pub const ALL:i32=48; 
	pub const AND:i32=49; 
	pub const ANY:i32=50; 
	pub const ARRAY:i32=51; 
	pub const AS:i32=52; 
	pub const ASC:i32=53; 
	pub const AVG:i32=54; 
	pub const BETWEEN:i32=55; 
	pub const BOTH:i32=56; 
	pub const BREADTH:i32=57; 
	pub const BY:i32=58; 
	pub const CASE:i32=59; 
	pub const CAST:i32=60; 
	pub const COLLATE:i32=61; 
	pub const COLUMN:i32=62; 
	pub const COLUMNS:i32=63; 
	pub const CONDITIONAL:i32=64; 
	pub const CONFLICT:i32=65; 
	pub const CONSTRAINT:i32=66; 
	pub const CONTAINS:i32=67; 
	pub const COUNT:i32=68; 
	pub const CROSS:i32=69; 
	pub const CUBE:i32=70; 
	pub const CURRENT:i32=71; 
	pub const CURRENT_DATE:i32=72; 
	pub const CURRENT_INSTANT:i32=73; 
	pub const CURRENT_TIME:i32=74; 
	pub const CURRENT_TIMESTAMP:i32=75; 
	pub const CYCLE:i32=76; 
	pub const DATE:i32=77; 
	pub const DATETIME:i32=78; 
	pub const DAY:i32=79; 
	pub const DEFAULT:i32=80; 
	pub const DELETE:i32=81; 
	pub const DEPTH:i32=82; 
	pub const DESC:i32=83; 
	pub const DISTINCT:i32=84; 
	pub const DO:i32=85; 
	pub const ELEMENT:i32=86; 
	pub const ELEMENTS:i32=87; 
	pub const ELSE:i32=88; 
	pub const EMPTY:i32=89; 
	pub const END:i32=90; 
	pub const ENTRY:i32=91; 
	pub const EPOCH:i32=92; 
	pub const ERROR:i32=93; 
	pub const ESCAPE:i32=94; 
	pub const EVERY:i32=95; 
	pub const EXCEPT:i32=96; 
	pub const EXCLUDE:i32=97; 
	pub const EXISTS:i32=98; 
	pub const EXTRACT:i32=99; 
	pub const FETCH:i32=100; 
	pub const FILTER:i32=101; 
	pub const FIRST:i32=102; 
	pub const FOLLOWING:i32=103; 
	pub const FOR:i32=104; 
	pub const FORMAT:i32=105; 
	pub const FROM:i32=106; 
	pub const FULL:i32=107; 
	pub const FUNCTION:i32=108; 
	pub const GROUP:i32=109; 
	pub const GROUPS:i32=110; 
	pub const HAVING:i32=111; 
	pub const HOUR:i32=112; 
	pub const IGNORE:i32=113; 
	pub const ILIKE:i32=114; 
	pub const IN:i32=115; 
	pub const INCLUDES:i32=116; 
	pub const INDEX:i32=117; 
	pub const INDICES:i32=118; 
	pub const INNER:i32=119; 
	pub const INSERT:i32=120; 
	pub const INSTANT:i32=121; 
	pub const INTERSECT:i32=122; 
	pub const INTERSECTS:i32=123; 
	pub const INTO:i32=124; 
	pub const IS:i32=125; 
	pub const JOIN:i32=126; 
	pub const JSON:i32=127; 
	pub const JSON_ARRAY:i32=128; 
	pub const JSON_ARRAYAGG:i32=129; 
	pub const JSON_EXISTS:i32=130; 
	pub const JSON_OBJECT:i32=131; 
	pub const JSON_OBJECTAGG:i32=132; 
	pub const JSON_QUERY:i32=133; 
	pub const JSON_TABLE:i32=134; 
	pub const JSON_VALUE:i32=135; 
	pub const KEY:i32=136; 
	pub const KEYS:i32=137; 
	pub const LAST:i32=138; 
	pub const LATERAL:i32=139; 
	pub const LEADING:i32=140; 
	pub const LEFT:i32=141; 
	pub const LIKE:i32=142; 
	pub const LIMIT:i32=143; 
	pub const LIST:i32=144; 
	pub const LISTAGG:i32=145; 
	pub const LOCAL:i32=146; 
	pub const LOCAL_DATE:i32=147; 
	pub const LOCAL_DATETIME:i32=148; 
	pub const LOCAL_TIME:i32=149; 
	pub const MAP:i32=150; 
	pub const MATERIALIZED:i32=151; 
	pub const MAX:i32=152; 
	pub const MAXELEMENT:i32=153; 
	pub const MAXINDEX:i32=154; 
	pub const MEMBER:i32=155; 
	pub const MICROSECOND:i32=156; 
	pub const MILLISECOND:i32=157; 
	pub const MIN:i32=158; 
	pub const MINELEMENT:i32=159; 
	pub const MININDEX:i32=160; 
	pub const MINUTE:i32=161; 
	pub const MONTH:i32=162; 
	pub const NAME:i32=163; 
	pub const NANOSECOND:i32=164; 
	pub const NESTED:i32=165; 
	pub const NEW:i32=166; 
	pub const NEXT:i32=167; 
	pub const NO:i32=168; 
	pub const NOT:i32=169; 
	pub const NOTHING:i32=170; 
	pub const NULLS:i32=171; 
	pub const OBJECT:i32=172; 
	pub const OF:i32=173; 
	pub const OFFSET:i32=174; 
	pub const OFFSET_DATETIME:i32=175; 
	pub const ON:i32=176; 
	pub const ONLY:i32=177; 
	pub const OR:i32=178; 
	pub const ORDER:i32=179; 
	pub const ORDINALITY:i32=180; 
	pub const OTHERS:i32=181; 
	pub const OUTER:i32=182; 
	pub const OVER:i32=183; 
	pub const OVERFLOW:i32=184; 
	pub const OVERLAY:i32=185; 
	pub const PAD:i32=186; 
	pub const PARTITION:i32=187; 
	pub const PASSING:i32=188; 
	pub const PATH:i32=189; 
	pub const PERCENT:i32=190; 
	pub const PLACING:i32=191; 
	pub const POSITION:i32=192; 
	pub const PRECEDING:i32=193; 
	pub const QUARTER:i32=194; 
	pub const RANGE:i32=195; 
	pub const REGEXP:i32=196; 
	pub const RESPECT:i32=197; 
	pub const RETURNING:i32=198; 
	pub const RIGHT:i32=199; 
	pub const ROLLUP:i32=200; 
	pub const ROW:i32=201; 
	pub const ROWS:i32=202; 
	pub const SEARCH:i32=203; 
	pub const SECOND:i32=204; 
	pub const SELECT:i32=205; 
	pub const SET:i32=206; 
	pub const SIZE:i32=207; 
	pub const SOME:i32=208; 
	pub const SUBSTRING:i32=209; 
	pub const SUM:i32=210; 
	pub const THEN:i32=211; 
	pub const TIES:i32=212; 
	pub const TIME:i32=213; 
	pub const TIMESTAMP:i32=214; 
	pub const TIMEZONE_HOUR:i32=215; 
	pub const TIMEZONE_MINUTE:i32=216; 
	pub const TO:i32=217; 
	pub const TRAILING:i32=218; 
	pub const TREAT:i32=219; 
	pub const TRIM:i32=220; 
	pub const TRUNC:i32=221; 
	pub const TRUNCATE:i32=222; 
	pub const TYPE:i32=223; 
	pub const UNBOUNDED:i32=224; 
	pub const UNCONDITIONAL:i32=225; 
	pub const UNION:i32=226; 
	pub const UNIQUE:i32=227; 
	pub const UPDATE:i32=228; 
	pub const USING:i32=229; 
	pub const VALUE:i32=230; 
	pub const VALUES:i32=231; 
	pub const WEEK:i32=232; 
	pub const WHEN:i32=233; 
	pub const WHERE:i32=234; 
	pub const WITH:i32=235; 
	pub const WITHIN:i32=236; 
	pub const WITHOUT:i32=237; 
	pub const WRAPPER:i32=238; 
	pub const XML:i32=239; 
	pub const XMLAGG:i32=240; 
	pub const XMLATTRIBUTES:i32=241; 
	pub const XMLELEMENT:i32=242; 
	pub const XMLEXISTS:i32=243; 
	pub const XMLFOREST:i32=244; 
	pub const XMLPI:i32=245; 
	pub const XMLQUERY:i32=246; 
	pub const XMLTABLE:i32=247; 
	pub const YEAR:i32=248; 
	pub const ZONED:i32=249; 
	pub const TRUE:i32=250; 
	pub const FALSE:i32=251; 
	pub const NULL:i32=252; 
	pub const IDENTIFIER:i32=253; 
	pub const QUOTED_IDENTIFIER:i32=254;
	pub const channelNames: [&'static str;0+2] = [
		"DEFAULT_TOKEN_CHANNEL", "HIDDEN"
	];

	pub const modeNames: [&'static str;1] = [
		"DEFAULT_MODE"
	];

	pub const ruleNames: [&'static str;272] = [
		"WS", "WS_CHAR", "COMMENT", "DIGIT", "HEX_DIGIT", "EXPONENT", "LONG_SUFFIX", 
		"FLOAT_SUFFIX", "DOUBLE_SUFFIX", "BIG_DECIMAL_SUFFIX", "BIG_INTEGER_SUFFIX", 
		"INTEGER_NUMBER", "FLOATING_POINT_NUMBER", "INTEGER_LITERAL", "LONG_LITERAL", 
		"FLOAT_LITERAL", "DOUBLE_LITERAL", "BIG_INTEGER_LITERAL", "BIG_DECIMAL_LITERAL", 
		"HEX_LITERAL", "SINGLE_QUOTE", "DOUBLE_QUOTE", "STRING_LITERAL", "JAVA_STRING_LITERAL", 
		"BACKSLASH", "ESCAPE_SEQUENCE", "UNICODE_ESCAPE", "BINARY_LITERAL", "TIMESTAMP_ESCAPE_START", 
		"DATE_ESCAPE_START", "TIME_ESCAPE_START", "EQUAL", "NOT_EQUAL", "GREATER", 
		"GREATER_EQUAL", "LESS", "LESS_EQUAL", "COMMA", "DOT", "LEFT_PAREN", "RIGHT_PAREN", 
		"LEFT_BRACKET", "RIGHT_BRACKET", "LEFT_BRACE", "RIGHT_BRACE", "PLUS", 
		"MINUS", "ASTERISK", "SLASH", "PERCENT_OP", "AMPERSAND", "SEMICOLON", 
		"COLON", "PIPE", "DOUBLE_PIPE", "QUESTION_MARK", "ARROW", "ID", "VERSION", 
		"VERSIONED", "NATURALID", "FK", "ABSENT", "ALL", "AND", "ANY", "ARRAY", 
		"AS", "ASC", "AVG", "BETWEEN", "BOTH", "BREADTH", "BY", "CASE", "CAST", 
		"COLLATE", "COLUMN", "COLUMNS", "CONDITIONAL", "CONFLICT", "CONSTRAINT", 
		"CONTAINS", "COUNT", "CROSS", "CUBE", "CURRENT", "CURRENT_DATE", "CURRENT_INSTANT", 
		"CURRENT_TIME", "CURRENT_TIMESTAMP", "CYCLE", "DATE", "DATETIME", "DAY", 
		"DEFAULT", "DELETE", "DEPTH", "DESC", "DISTINCT", "DO", "ELEMENT", "ELEMENTS", 
		"ELSE", "EMPTY", "END", "ENTRY", "EPOCH", "ERROR", "ESCAPE", "EVERY", 
		"EXCEPT", "EXCLUDE", "EXISTS", "EXTRACT", "FETCH", "FILTER", "FIRST", 
		"FOLLOWING", "FOR", "FORMAT", "FROM", "FULL", "FUNCTION", "GROUP", "GROUPS", 
		"HAVING", "HOUR", "IGNORE", "ILIKE", "IN", "INCLUDES", "INDEX", "INDICES", 
		"INNER", "INSERT", "INSTANT", "INTERSECT", "INTERSECTS", "INTO", "IS", 
		"JOIN", "JSON", "JSON_ARRAY", "JSON_ARRAYAGG", "JSON_EXISTS", "JSON_OBJECT", 
		"JSON_OBJECTAGG", "JSON_QUERY", "JSON_TABLE", "JSON_VALUE", "KEY", "KEYS", 
		"LAST", "LATERAL", "LEADING", "LEFT", "LIKE", "LIMIT", "LIST", "LISTAGG", 
		"LOCAL", "LOCAL_DATE", "LOCAL_DATETIME", "LOCAL_TIME", "MAP", "MATERIALIZED", 
		"MAX", "MAXELEMENT", "MAXINDEX", "MEMBER", "MICROSECOND", "MILLISECOND", 
		"MIN", "MINELEMENT", "MININDEX", "MINUTE", "MONTH", "NAME", "NANOSECOND", 
		"NESTED", "NEW", "NEXT", "NO", "NOT", "NOTHING", "NULLS", "OBJECT", "OF", 
		"OFFSET", "OFFSET_DATETIME", "ON", "ONLY", "OR", "ORDER", "ORDINALITY", 
		"OTHERS", "OUTER", "OVER", "OVERFLOW", "OVERLAY", "PAD", "PARTITION", 
		"PASSING", "PATH", "PERCENT", "PLACING", "POSITION", "PRECEDING", "QUARTER", 
		"RANGE", "REGEXP", "RESPECT", "RETURNING", "RIGHT", "ROLLUP", "ROW", "ROWS", 
		"SEARCH", "SECOND", "SELECT", "SET", "SIZE", "SOME", "SUBSTRING", "SUM", 
		"THEN", "TIES", "TIME", "TIMESTAMP", "TIMEZONE_HOUR", "TIMEZONE_MINUTE", 
		"TO", "TRAILING", "TREAT", "TRIM", "TRUNC", "TRUNCATE", "TYPE", "UNBOUNDED", 
		"UNCONDITIONAL", "UNION", "UNIQUE", "UPDATE", "USING", "VALUE", "VALUES", 
		"WEEK", "WHEN", "WHERE", "WITH", "WITHIN", "WITHOUT", "WRAPPER", "XML", 
		"XMLAGG", "XMLATTRIBUTES", "XMLELEMENT", "XMLEXISTS", "XMLFOREST", "XMLPI", 
		"XMLQUERY", "XMLTABLE", "YEAR", "ZONED", "TRUE", "FALSE", "NULL", "LETTER", 
		"IDENTIFIER", "BACKTICK", "QUOTED_IDENTIFIER"
	];


	pub const _LITERAL_NAMES: [Option<&'static str>;42] = [
		None, None, None, None, None, None, None, None, None, None, None, None, 
		None, Some("'{ts'"), Some("'{d'"), Some("'{t'"), Some("'='"), None, Some("'>'"), 
		Some("'>='"), Some("'<'"), Some("'<='"), Some("','"), Some("'.'"), Some("'('"), 
		Some("')'"), Some("'['"), Some("']'"), Some("'{'"), Some("'}'"), Some("'+'"), 
		Some("'-'"), Some("'*'"), Some("'/'"), Some("'%'"), Some("'&'"), Some("';'"), 
		Some("':'"), Some("'|'"), Some("'||'"), Some("'?'"), Some("'->'")
	];
	pub const _SYMBOLIC_NAMES: [Option<&'static str>;255]  = [
		None, Some("WS"), Some("COMMENT"), Some("INTEGER_LITERAL"), Some("LONG_LITERAL"), 
		Some("FLOAT_LITERAL"), Some("DOUBLE_LITERAL"), Some("BIG_INTEGER_LITERAL"), 
		Some("BIG_DECIMAL_LITERAL"), Some("HEX_LITERAL"), Some("STRING_LITERAL"), 
		Some("JAVA_STRING_LITERAL"), Some("BINARY_LITERAL"), Some("TIMESTAMP_ESCAPE_START"), 
		Some("DATE_ESCAPE_START"), Some("TIME_ESCAPE_START"), Some("EQUAL"), Some("NOT_EQUAL"), 
		Some("GREATER"), Some("GREATER_EQUAL"), Some("LESS"), Some("LESS_EQUAL"), 
		Some("COMMA"), Some("DOT"), Some("LEFT_PAREN"), Some("RIGHT_PAREN"), Some("LEFT_BRACKET"), 
		Some("RIGHT_BRACKET"), Some("LEFT_BRACE"), Some("RIGHT_BRACE"), Some("PLUS"), 
		Some("MINUS"), Some("ASTERISK"), Some("SLASH"), Some("PERCENT_OP"), Some("AMPERSAND"), 
		Some("SEMICOLON"), Some("COLON"), Some("PIPE"), Some("DOUBLE_PIPE"), Some("QUESTION_MARK"), 
		Some("ARROW"), Some("ID"), Some("VERSION"), Some("VERSIONED"), Some("NATURALID"), 
		Some("FK"), Some("ABSENT"), Some("ALL"), Some("AND"), Some("ANY"), Some("ARRAY"), 
		Some("AS"), Some("ASC"), Some("AVG"), Some("BETWEEN"), Some("BOTH"), Some("BREADTH"), 
		Some("BY"), Some("CASE"), Some("CAST"), Some("COLLATE"), Some("COLUMN"), 
		Some("COLUMNS"), Some("CONDITIONAL"), Some("CONFLICT"), Some("CONSTRAINT"), 
		Some("CONTAINS"), Some("COUNT"), Some("CROSS"), Some("CUBE"), Some("CURRENT"), 
		Some("CURRENT_DATE"), Some("CURRENT_INSTANT"), Some("CURRENT_TIME"), Some("CURRENT_TIMESTAMP"), 
		Some("CYCLE"), Some("DATE"), Some("DATETIME"), Some("DAY"), Some("DEFAULT"), 
		Some("DELETE"), Some("DEPTH"), Some("DESC"), Some("DISTINCT"), Some("DO"), 
		Some("ELEMENT"), Some("ELEMENTS"), Some("ELSE"), Some("EMPTY"), Some("END"), 
		Some("ENTRY"), Some("EPOCH"), Some("ERROR"), Some("ESCAPE"), Some("EVERY"), 
		Some("EXCEPT"), Some("EXCLUDE"), Some("EXISTS"), Some("EXTRACT"), Some("FETCH"), 
		Some("FILTER"), Some("FIRST"), Some("FOLLOWING"), Some("FOR"), Some("FORMAT"), 
		Some("FROM"), Some("FULL"), Some("FUNCTION"), Some("GROUP"), Some("GROUPS"), 
		Some("HAVING"), Some("HOUR"), Some("IGNORE"), Some("ILIKE"), Some("IN"), 
		Some("INCLUDES"), Some("INDEX"), Some("INDICES"), Some("INNER"), Some("INSERT"), 
		Some("INSTANT"), Some("INTERSECT"), Some("INTERSECTS"), Some("INTO"), 
		Some("IS"), Some("JOIN"), Some("JSON"), Some("JSON_ARRAY"), Some("JSON_ARRAYAGG"), 
		Some("JSON_EXISTS"), Some("JSON_OBJECT"), Some("JSON_OBJECTAGG"), Some("JSON_QUERY"), 
		Some("JSON_TABLE"), Some("JSON_VALUE"), Some("KEY"), Some("KEYS"), Some("LAST"), 
		Some("LATERAL"), Some("LEADING"), Some("LEFT"), Some("LIKE"), Some("LIMIT"), 
		Some("LIST"), Some("LISTAGG"), Some("LOCAL"), Some("LOCAL_DATE"), Some("LOCAL_DATETIME"), 
		Some("LOCAL_TIME"), Some("MAP"), Some("MATERIALIZED"), Some("MAX"), Some("MAXELEMENT"), 
		Some("MAXINDEX"), Some("MEMBER"), Some("MICROSECOND"), Some("MILLISECOND"), 
		Some("MIN"), Some("MINELEMENT"), Some("MININDEX"), Some("MINUTE"), Some("MONTH"), 
		Some("NAME"), Some("NANOSECOND"), Some("NESTED"), Some("NEW"), Some("NEXT"), 
		Some("NO"), Some("NOT"), Some("NOTHING"), Some("NULLS"), Some("OBJECT"), 
		Some("OF"), Some("OFFSET"), Some("OFFSET_DATETIME"), Some("ON"), Some("ONLY"), 
		Some("OR"), Some("ORDER"), Some("ORDINALITY"), Some("OTHERS"), Some("OUTER"), 
		Some("OVER"), Some("OVERFLOW"), Some("OVERLAY"), Some("PAD"), Some("PARTITION"), 
		Some("PASSING"), Some("PATH"), Some("PERCENT"), Some("PLACING"), Some("POSITION"), 
		Some("PRECEDING"), Some("QUARTER"), Some("RANGE"), Some("REGEXP"), Some("RESPECT"), 
		Some("RETURNING"), Some("RIGHT"), Some("ROLLUP"), Some("ROW"), Some("ROWS"), 
		Some("SEARCH"), Some("SECOND"), Some("SELECT"), Some("SET"), Some("SIZE"), 
		Some("SOME"), Some("SUBSTRING"), Some("SUM"), Some("THEN"), Some("TIES"), 
		Some("TIME"), Some("TIMESTAMP"), Some("TIMEZONE_HOUR"), Some("TIMEZONE_MINUTE"), 
		Some("TO"), Some("TRAILING"), Some("TREAT"), Some("TRIM"), Some("TRUNC"), 
		Some("TRUNCATE"), Some("TYPE"), Some("UNBOUNDED"), Some("UNCONDITIONAL"), 
		Some("UNION"), Some("UNIQUE"), Some("UPDATE"), Some("USING"), Some("VALUE"), 
		Some("VALUES"), Some("WEEK"), Some("WHEN"), Some("WHERE"), Some("WITH"), 
		Some("WITHIN"), Some("WITHOUT"), Some("WRAPPER"), Some("XML"), Some("XMLAGG"), 
		Some("XMLATTRIBUTES"), Some("XMLELEMENT"), Some("XMLEXISTS"), Some("XMLFOREST"), 
		Some("XMLPI"), Some("XMLQUERY"), Some("XMLTABLE"), Some("YEAR"), Some("ZONED"), 
		Some("TRUE"), Some("FALSE"), Some("NULL"), Some("IDENTIFIER"), Some("QUOTED_IDENTIFIER")
	];
	lazy_static!{
	    static ref _shared_context_cache: Arc<PredictionContextCache> = Arc::new(PredictionContextCache::new());
		static ref VOCABULARY: Box<dyn Vocabulary> = Box::new(VocabularyImpl::new(_LITERAL_NAMES.iter(), _SYMBOLIC_NAMES.iter(), None));
	}


pub type LexerContext<'input> = BaseRuleContext<'input,EmptyCustomRuleContext<'input,LocalTokenFactory<'input> >>;
pub type LocalTokenFactory<'input> = CommonTokenFactory;

type From<'a> = <LocalTokenFactory<'a> as TokenFactory<'a> >::From;

pub struct HqlLexer<'input, Input:CharStream<From<'input> >> {
	base: BaseLexer<'input,HqlLexerActions,Input,LocalTokenFactory<'input>>,
}

antlr4rust::tid! { impl<'input,Input> TidAble<'input> for HqlLexer<'input,Input> where Input:CharStream<From<'input> > }

impl<'input, Input:CharStream<From<'input> >> Deref for HqlLexer<'input,Input>{
	type Target = BaseLexer<'input,HqlLexerActions,Input,LocalTokenFactory<'input>>;

	fn deref(&self) -> &Self::Target {
		&self.base
	}
}

impl<'input, Input:CharStream<From<'input> >> DerefMut for HqlLexer<'input,Input>{
	fn deref_mut(&mut self) -> &mut Self::Target {
		&mut self.base
	}
}


impl<'input, Input:CharStream<From<'input> >> HqlLexer<'input,Input>{
    fn get_rule_names(&self) -> &'static [&'static str] {
        &ruleNames
    }
    fn get_literal_names(&self) -> &[Option<&str>] {
        &_LITERAL_NAMES
    }

    fn get_symbolic_names(&self) -> &[Option<&str>] {
        &_SYMBOLIC_NAMES
    }

    fn get_grammar_file_name(&self) -> &'static str {
        "HqlLexer.g4"
    }

	pub fn new_with_token_factory(input: Input, tf: &'input LocalTokenFactory<'input>) -> Self {
    	Self {
			base: BaseLexer::new_base_lexer(
				input,
				LexerATNSimulator::new_lexer_atnsimulator(
					_ATN.clone(),
					_decision_to_DFA.clone(),
					_shared_context_cache.clone(),
				),
				HqlLexerActions{},
				tf
			)
	    }
	}
}

impl<'input, Input:CharStream<From<'input> >> HqlLexer<'input,Input> where &'input LocalTokenFactory<'input>:Default{
	pub fn new(input: Input) -> Self{
		HqlLexer::new_with_token_factory(input, <&LocalTokenFactory<'input> as Default>::default())
	}
}

pub struct HqlLexerActions {
}

impl HqlLexerActions{
}

impl<'input, Input:CharStream<From<'input> >> Actions<'input,BaseLexer<'input,HqlLexerActions,Input,LocalTokenFactory<'input>>> for HqlLexerActions{
	}

	impl<'input, Input:CharStream<From<'input> >> HqlLexer<'input,Input>{

}

impl<'input, Input:CharStream<From<'input> >> LexerRecog<'input,BaseLexer<'input,HqlLexerActions,Input,LocalTokenFactory<'input>>> for HqlLexerActions{
}
impl<'input> TokenAware<'input> for HqlLexerActions{
	type TF = LocalTokenFactory<'input>;
}

impl<'input, Input:CharStream<From<'input> >> TokenSource<'input> for HqlLexer<'input,Input>{
	type TF = LocalTokenFactory<'input>;

    fn next_token(&mut self) -> <Self::TF as TokenFactory<'input>>::Tok {
        self.base.next_token()
    }

    fn get_line(&self) -> isize {
        self.base.get_line()
    }

    fn get_char_position_in_line(&self) -> isize {
        self.base.get_char_position_in_line()
    }

    fn get_input_stream(&mut self) -> Option<&mut dyn IntStream> {
        self.base.get_input_stream()
    }

	fn get_source_name(&self) -> String {
		self.base.get_source_name()
	}

    fn get_token_factory(&self) -> &'input Self::TF {
        self.base.get_token_factory()
    }

    fn get_dfa_string(&self) -> String {
        self.base.get_dfa_string()
    }
}


		lazy_static!{
	    static ref _ATN: Arc<ATN> =
	        Arc::new(ATNDeserializer::new(None).deserialize(&mut _serializedATN.iter()));
	    static ref _decision_to_DFA: Arc<Vec<antlr4rust::RwLock<DFA>>> = {
	        let mut dfa = Vec::new();
	        let size = _ATN.decision_to_state.len() as i32;
	        for i in 0..size {
	            dfa.push(DFA::new(
	                _ATN.clone(),
	                _ATN.get_decision_state(i),
	                i,
	            ).into())
	        }
	        Arc::new(dfa)
	    };
		static ref _serializedATN: Vec<i32> = vec![
			4, 0, 254, 2402, 6, -1, 2, 0, 7, 0, 2, 1, 7, 1, 2, 2, 7, 2, 2, 3, 7, 
			3, 2, 4, 7, 4, 2, 5, 7, 5, 2, 6, 7, 6, 2, 7, 7, 7, 2, 8, 7, 8, 2, 9, 
			7, 9, 2, 10, 7, 10, 2, 11, 7, 11, 2, 12, 7, 12, 2, 13, 7, 13, 2, 14, 
			7, 14, 2, 15, 7, 15, 2, 16, 7, 16, 2, 17, 7, 17, 2, 18, 7, 18, 2, 19, 
			7, 19, 2, 20, 7, 20, 2, 21, 7, 21, 2, 22, 7, 22, 2, 23, 7, 23, 2, 24, 
			7, 24, 2, 25, 7, 25, 2, 26, 7, 26, 2, 27, 7, 27, 2, 28, 7, 28, 2, 29, 
			7, 29, 2, 30, 7, 30, 2, 31, 7, 31, 2, 32, 7, 32, 2, 33, 7, 33, 2, 34, 
			7, 34, 2, 35, 7, 35, 2, 36, 7, 36, 2, 37, 7, 37, 2, 38, 7, 38, 2, 39, 
			7, 39, 2, 40, 7, 40, 2, 41, 7, 41, 2, 42, 7, 42, 2, 43, 7, 43, 2, 44, 
			7, 44, 2, 45, 7, 45, 2, 46, 7, 46, 2, 47, 7, 47, 2, 48, 7, 48, 2, 49, 
			7, 49, 2, 50, 7, 50, 2, 51, 7, 51, 2, 52, 7, 52, 2, 53, 7, 53, 2, 54, 
			7, 54, 2, 55, 7, 55, 2, 56, 7, 56, 2, 57, 7, 57, 2, 58, 7, 58, 2, 59, 
			7, 59, 2, 60, 7, 60, 2, 61, 7, 61, 2, 62, 7, 62, 2, 63, 7, 63, 2, 64, 
			7, 64, 2, 65, 7, 65, 2, 66, 7, 66, 2, 67, 7, 67, 2, 68, 7, 68, 2, 69, 
			7, 69, 2, 70, 7, 70, 2, 71, 7, 71, 2, 72, 7, 72, 2, 73, 7, 73, 2, 74, 
			7, 74, 2, 75, 7, 75, 2, 76, 7, 76, 2, 77, 7, 77, 2, 78, 7, 78, 2, 79, 
			7, 79, 2, 80, 7, 80, 2, 81, 7, 81, 2, 82, 7, 82, 2, 83, 7, 83, 2, 84, 
			7, 84, 2, 85, 7, 85, 2, 86, 7, 86, 2, 87, 7, 87, 2, 88, 7, 88, 2, 89, 
			7, 89, 2, 90, 7, 90, 2, 91, 7, 91, 2, 92, 7, 92, 2, 93, 7, 93, 2, 94, 
			7, 94, 2, 95, 7, 95, 2, 96, 7, 96, 2, 97, 7, 97, 2, 98, 7, 98, 2, 99, 
			7, 99, 2, 100, 7, 100, 2, 101, 7, 101, 2, 102, 7, 102, 2, 103, 7, 103, 
			2, 104, 7, 104, 2, 105, 7, 105, 2, 106, 7, 106, 2, 107, 7, 107, 2, 108, 
			7, 108, 2, 109, 7, 109, 2, 110, 7, 110, 2, 111, 7, 111, 2, 112, 7, 112, 
			2, 113, 7, 113, 2, 114, 7, 114, 2, 115, 7, 115, 2, 116, 7, 116, 2, 117, 
			7, 117, 2, 118, 7, 118, 2, 119, 7, 119, 2, 120, 7, 120, 2, 121, 7, 121, 
			2, 122, 7, 122, 2, 123, 7, 123, 2, 124, 7, 124, 2, 125, 7, 125, 2, 126, 
			7, 126, 2, 127, 7, 127, 2, 128, 7, 128, 2, 129, 7, 129, 2, 130, 7, 130, 
			2, 131, 7, 131, 2, 132, 7, 132, 2, 133, 7, 133, 2, 134, 7, 134, 2, 135, 
			7, 135, 2, 136, 7, 136, 2, 137, 7, 137, 2, 138, 7, 138, 2, 139, 7, 139, 
			2, 140, 7, 140, 2, 141, 7, 141, 2, 142, 7, 142, 2, 143, 7, 143, 2, 144, 
			7, 144, 2, 145, 7, 145, 2, 146, 7, 146, 2, 147, 7, 147, 2, 148, 7, 148, 
			2, 149, 7, 149, 2, 150, 7, 150, 2, 151, 7, 151, 2, 152, 7, 152, 2, 153, 
			7, 153, 2, 154, 7, 154, 2, 155, 7, 155, 2, 156, 7, 156, 2, 157, 7, 157, 
			2, 158, 7, 158, 2, 159, 7, 159, 2, 160, 7, 160, 2, 161, 7, 161, 2, 162, 
			7, 162, 2, 163, 7, 163, 2, 164, 7, 164, 2, 165, 7, 165, 2, 166, 7, 166, 
			2, 167, 7, 167, 2, 168, 7, 168, 2, 169, 7, 169, 2, 170, 7, 170, 2, 171, 
			7, 171, 2, 172, 7, 172, 2, 173, 7, 173, 2, 174, 7, 174, 2, 175, 7, 175, 
			2, 176, 7, 176, 2, 177, 7, 177, 2, 178, 7, 178, 2, 179, 7, 179, 2, 180, 
			7, 180, 2, 181, 7, 181, 2, 182, 7, 182, 2, 183, 7, 183, 2, 184, 7, 184, 
			2, 185, 7, 185, 2, 186, 7, 186, 2, 187, 7, 187, 2, 188, 7, 188, 2, 189, 
			7, 189, 2, 190, 7, 190, 2, 191, 7, 191, 2, 192, 7, 192, 2, 193, 7, 193, 
			2, 194, 7, 194, 2, 195, 7, 195, 2, 196, 7, 196, 2, 197, 7, 197, 2, 198, 
			7, 198, 2, 199, 7, 199, 2, 200, 7, 200, 2, 201, 7, 201, 2, 202, 7, 202, 
			2, 203, 7, 203, 2, 204, 7, 204, 2, 205, 7, 205, 2, 206, 7, 206, 2, 207, 
			7, 207, 2, 208, 7, 208, 2, 209, 7, 209, 2, 210, 7, 210, 2, 211, 7, 211, 
			2, 212, 7, 212, 2, 213, 7, 213, 2, 214, 7, 214, 2, 215, 7, 215, 2, 216, 
			7, 216, 2, 217, 7, 217, 2, 218, 7, 218, 2, 219, 7, 219, 2, 220, 7, 220, 
			2, 221, 7, 221, 2, 222, 7, 222, 2, 223, 7, 223, 2, 224, 7, 224, 2, 225, 
			7, 225, 2, 226, 7, 226, 2, 227, 7, 227, 2, 228, 7, 228, 2, 229, 7, 229, 
			2, 230, 7, 230, 2, 231, 7, 231, 2, 232, 7, 232, 2, 233, 7, 233, 2, 234, 
			7, 234, 2, 235, 7, 235, 2, 236, 7, 236, 2, 237, 7, 237, 2, 238, 7, 238, 
			2, 239, 7, 239, 2, 240, 7, 240, 2, 241, 7, 241, 2, 242, 7, 242, 2, 243, 
			7, 243, 2, 244, 7, 244, 2, 245, 7, 245, 2, 246, 7, 246, 2, 247, 7, 247, 
			2, 248, 7, 248, 2, 249, 7, 249, 2, 250, 7, 250, 2, 251, 7, 251, 2, 252, 
			7, 252, 2, 253, 7, 253, 2, 254, 7, 254, 2, 255, 7, 255, 2, 256, 7, 256, 
			2, 257, 7, 257, 2, 258, 7, 258, 2, 259, 7, 259, 2, 260, 7, 260, 2, 261, 
			7, 261, 2, 262, 7, 262, 2, 263, 7, 263, 2, 264, 7, 264, 2, 265, 7, 265, 
			2, 266, 7, 266, 2, 267, 7, 267, 2, 268, 7, 268, 2, 269, 7, 269, 2, 270, 
			7, 270, 2, 271, 7, 271, 1, 0, 4, 0, 547, 8, 0, 11, 0, 12, 0, 548, 1, 
			0, 1, 0, 1, 1, 1, 1, 1, 2, 1, 2, 1, 2, 1, 2, 1, 2, 1, 2, 5, 2, 561, 8, 
			2, 10, 2, 12, 2, 564, 9, 2, 1, 2, 1, 2, 1, 2, 1, 2, 1, 2, 1, 3, 1, 3, 
			1, 4, 1, 4, 1, 5, 1, 5, 3, 5, 577, 8, 5, 1, 5, 4, 5, 580, 8, 5, 11, 5, 
			12, 5, 581, 1, 6, 1, 6, 1, 7, 1, 7, 1, 8, 1, 8, 1, 9, 1, 9, 1, 9, 1, 
			10, 1, 10, 1, 10, 1, 11, 4, 11, 597, 8, 11, 11, 11, 12, 11, 598, 1, 12, 
			4, 12, 602, 8, 12, 11, 12, 12, 12, 603, 1, 12, 1, 12, 5, 12, 608, 8, 
			12, 10, 12, 12, 12, 611, 9, 12, 1, 12, 3, 12, 614, 8, 12, 1, 12, 1, 12, 
			4, 12, 618, 8, 12, 11, 12, 12, 12, 619, 1, 12, 3, 12, 623, 8, 12, 1, 
			12, 4, 12, 626, 8, 12, 11, 12, 12, 12, 627, 1, 12, 1, 12, 1, 12, 4, 12, 
			633, 8, 12, 11, 12, 12, 12, 634, 3, 12, 637, 8, 12, 1, 13, 1, 13, 1, 
			13, 5, 13, 642, 8, 13, 10, 13, 12, 13, 645, 9, 13, 1, 14, 1, 14, 1, 14, 
			5, 14, 650, 8, 14, 10, 14, 12, 14, 653, 9, 14, 1, 14, 1, 14, 1, 15, 1, 
			15, 1, 15, 1, 16, 1, 16, 3, 16, 662, 8, 16, 1, 17, 1, 17, 1, 17, 1, 18, 
			1, 18, 1, 18, 1, 19, 1, 19, 1, 19, 4, 19, 673, 8, 19, 11, 19, 12, 19, 
			674, 1, 19, 3, 19, 678, 8, 19, 1, 20, 1, 20, 1, 21, 1, 21, 1, 22, 1, 
			22, 1, 22, 1, 22, 1, 22, 5, 22, 689, 8, 22, 10, 22, 12, 22, 692, 9, 22, 
			1, 22, 1, 22, 1, 23, 1, 23, 1, 23, 5, 23, 699, 8, 23, 10, 23, 12, 23, 
			702, 9, 23, 1, 23, 1, 23, 1, 23, 1, 23, 1, 23, 1, 23, 5, 23, 710, 8, 
			23, 10, 23, 12, 23, 713, 9, 23, 1, 23, 1, 23, 1, 23, 1, 23, 1, 23, 1, 
			23, 5, 23, 721, 8, 23, 10, 23, 12, 23, 724, 9, 23, 1, 23, 1, 23, 3, 23, 
			728, 8, 23, 1, 24, 1, 24, 1, 25, 1, 25, 1, 25, 1, 25, 1, 25, 1, 25, 1, 
			25, 1, 25, 1, 25, 3, 25, 741, 8, 25, 1, 26, 1, 26, 1, 26, 1, 26, 1, 26, 
			1, 26, 1, 27, 1, 27, 1, 27, 1, 27, 1, 27, 5, 27, 754, 8, 27, 10, 27, 
			12, 27, 757, 9, 27, 1, 27, 1, 27, 1, 27, 1, 27, 1, 27, 1, 27, 1, 27, 
			5, 27, 766, 8, 27, 10, 27, 12, 27, 769, 9, 27, 1, 27, 1, 27, 3, 27, 773, 
			8, 27, 1, 28, 1, 28, 1, 28, 1, 28, 1, 29, 1, 29, 1, 29, 1, 30, 1, 30, 
			1, 30, 1, 31, 1, 31, 1, 32, 1, 32, 1, 32, 1, 32, 1, 32, 1, 32, 3, 32, 
			793, 8, 32, 1, 33, 1, 33, 1, 34, 1, 34, 1, 34, 1, 35, 1, 35, 1, 36, 1, 
			36, 1, 36, 1, 37, 1, 37, 1, 38, 1, 38, 1, 39, 1, 39, 1, 40, 1, 40, 1, 
			41, 1, 41, 1, 42, 1, 42, 1, 43, 1, 43, 1, 44, 1, 44, 1, 45, 1, 45, 1, 
			46, 1, 46, 1, 47, 1, 47, 1, 48, 1, 48, 1, 49, 1, 49, 1, 50, 1, 50, 1, 
			51, 1, 51, 1, 52, 1, 52, 1, 53, 1, 53, 1, 54, 1, 54, 1, 54, 1, 55, 1, 
			55, 1, 56, 1, 56, 1, 56, 1, 57, 1, 57, 1, 57, 1, 58, 1, 58, 1, 58, 1, 
			58, 1, 58, 1, 58, 1, 58, 1, 58, 1, 59, 1, 59, 1, 59, 1, 59, 1, 59, 1, 
			59, 1, 59, 1, 59, 1, 59, 1, 59, 1, 60, 1, 60, 1, 60, 1, 60, 1, 60, 1, 
			60, 1, 60, 1, 60, 1, 60, 1, 60, 1, 61, 1, 61, 1, 61, 1, 62, 1, 62, 1, 
			62, 1, 62, 1, 62, 1, 62, 1, 62, 1, 63, 1, 63, 1, 63, 1, 63, 1, 64, 1, 
			64, 1, 64, 1, 64, 1, 65, 1, 65, 1, 65, 1, 65, 1, 66, 1, 66, 1, 66, 1, 
			66, 1, 66, 1, 66, 1, 67, 1, 67, 1, 67, 1, 68, 1, 68, 1, 68, 1, 68, 1, 
			69, 1, 69, 1, 69, 1, 69, 1, 70, 1, 70, 1, 70, 1, 70, 1, 70, 1, 70, 1, 
			70, 1, 70, 1, 71, 1, 71, 1, 71, 1, 71, 1, 71, 1, 72, 1, 72, 1, 72, 1, 
			72, 1, 72, 1, 72, 1, 72, 1, 72, 1, 73, 1, 73, 1, 73, 1, 74, 1, 74, 1, 
			74, 1, 74, 1, 74, 1, 75, 1, 75, 1, 75, 1, 75, 1, 75, 1, 76, 1, 76, 1, 
			76, 1, 76, 1, 76, 1, 76, 1, 76, 1, 76, 1, 77, 1, 77, 1, 77, 1, 77, 1, 
			77, 1, 77, 1, 77, 1, 78, 1, 78, 1, 78, 1, 78, 1, 78, 1, 78, 1, 78, 1, 
			78, 1, 79, 1, 79, 1, 79, 1, 79, 1, 79, 1, 79, 1, 79, 1, 79, 1, 79, 1, 
			79, 1, 79, 1, 79, 1, 80, 1, 80, 1, 80, 1, 80, 1, 80, 1, 80, 1, 80, 1, 
			80, 1, 80, 1, 81, 1, 81, 1, 81, 1, 81, 1, 81, 1, 81, 1, 81, 1, 81, 1, 
			81, 1, 81, 1, 81, 1, 82, 1, 82, 1, 82, 1, 82, 1, 82, 1, 82, 1, 82, 1, 
			82, 1, 82, 1, 83, 1, 83, 1, 83, 1, 83, 1, 83, 1, 83, 1, 84, 1, 84, 1, 
			84, 1, 84, 1, 84, 1, 84, 1, 85, 1, 85, 1, 85, 1, 85, 1, 85, 1, 86, 1, 
			86, 1, 86, 1, 86, 1, 86, 1, 86, 1, 86, 1, 86, 1, 87, 1, 87, 1, 87, 1, 
			87, 1, 87, 1, 87, 1, 87, 1, 87, 1, 87, 1, 87, 1, 87, 1, 87, 1, 87, 1, 
			88, 1, 88, 1, 88, 1, 88, 1, 88, 1, 88, 1, 88, 1, 88, 1, 88, 1, 88, 1, 
			88, 1, 88, 1, 88, 1, 88, 1, 88, 1, 88, 1, 89, 1, 89, 1, 89, 1, 89, 1, 
			89, 1, 89, 1, 89, 1, 89, 1, 89, 1, 89, 1, 89, 1, 89, 1, 89, 1, 90, 1, 
			90, 1, 90, 1, 90, 1, 90, 1, 90, 1, 90, 1, 90, 1, 90, 1, 90, 1, 90, 1, 
			90, 1, 90, 1, 90, 1, 90, 1, 90, 1, 90, 1, 90, 1, 91, 1, 91, 1, 91, 1, 
			91, 1, 91, 1, 91, 1, 92, 1, 92, 1, 92, 1, 92, 1, 92, 1, 93, 1, 93, 1, 
			93, 1, 93, 1, 93, 1, 93, 1, 93, 1, 93, 1, 93, 1, 94, 1, 94, 1, 94, 1, 
			94, 1, 95, 1, 95, 1, 95, 1, 95, 1, 95, 1, 95, 1, 95, 1, 95, 1, 96, 1, 
			96, 1, 96, 1, 96, 1, 96, 1, 96, 1, 96, 1, 97, 1, 97, 1, 97, 1, 97, 1, 
			97, 1, 97, 1, 98, 1, 98, 1, 98, 1, 98, 1, 98, 1, 99, 1, 99, 1, 99, 1, 
			99, 1, 99, 1, 99, 1, 99, 1, 99, 1, 99, 1, 100, 1, 100, 1, 100, 1, 101, 
			1, 101, 1, 101, 1, 101, 1, 101, 1, 101, 1, 101, 1, 101, 1, 102, 1, 102, 
			1, 102, 1, 102, 1, 102, 1, 102, 1, 102, 1, 102, 1, 102, 1, 103, 1, 103, 
			1, 103, 1, 103, 1, 103, 1, 104, 1, 104, 1, 104, 1, 104, 1, 104, 1, 104, 
			1, 105, 1, 105, 1, 105, 1, 105, 1, 106, 1, 106, 1, 106, 1, 106, 1, 106, 
			1, 106, 1, 107, 1, 107, 1, 107, 1, 107, 1, 107, 1, 107, 1, 108, 1, 108, 
			1, 108, 1, 108, 1, 108, 1, 108, 1, 109, 1, 109, 1, 109, 1, 109, 1, 109, 
			1, 109, 1, 109, 1, 110, 1, 110, 1, 110, 1, 110, 1, 110, 1, 110, 1, 111, 
			1, 111, 1, 111, 1, 111, 1, 111, 1, 111, 1, 111, 1, 112, 1, 112, 1, 112, 
			1, 112, 1, 112, 1, 112, 1, 112, 1, 112, 1, 113, 1, 113, 1, 113, 1, 113, 
			1, 113, 1, 113, 1, 113, 1, 114, 1, 114, 1, 114, 1, 114, 1, 114, 1, 114, 
			1, 114, 1, 114, 1, 115, 1, 115, 1, 115, 1, 115, 1, 115, 1, 115, 1, 116, 
			1, 116, 1, 116, 1, 116, 1, 116, 1, 116, 1, 116, 1, 117, 1, 117, 1, 117, 
			1, 117, 1, 117, 1, 117, 1, 118, 1, 118, 1, 118, 1, 118, 1, 118, 1, 118, 
			1, 118, 1, 118, 1, 118, 1, 118, 1, 119, 1, 119, 1, 119, 1, 119, 1, 120, 
			1, 120, 1, 120, 1, 120, 1, 120, 1, 120, 1, 120, 1, 121, 1, 121, 1, 121, 
			1, 121, 1, 121, 1, 122, 1, 122, 1, 122, 1, 122, 1, 122, 1, 123, 1, 123, 
			1, 123, 1, 123, 1, 123, 1, 123, 1, 123, 1, 123, 1, 123, 1, 124, 1, 124, 
			1, 124, 1, 124, 1, 124, 1, 124, 1, 125, 1, 125, 1, 125, 1, 125, 1, 125, 
			1, 125, 1, 125, 1, 126, 1, 126, 1, 126, 1, 126, 1, 126, 1, 126, 1, 126, 
			1, 127, 1, 127, 1, 127, 1, 127, 1, 127, 1, 128, 1, 128, 1, 128, 1, 128, 
			1, 128, 1, 128, 1, 128, 1, 129, 1, 129, 1, 129, 1, 129, 1, 129, 1, 129, 
			1, 130, 1, 130, 1, 130, 1, 131, 1, 131, 1, 131, 1, 131, 1, 131, 1, 131, 
			1, 131, 1, 131, 1, 131, 1, 132, 1, 132, 1, 132, 1, 132, 1, 132, 1, 132, 
			1, 133, 1, 133, 1, 133, 1, 133, 1, 133, 1, 133, 1, 133, 1, 133, 1, 134, 
			1, 134, 1, 134, 1, 134, 1, 134, 1, 134, 1, 135, 1, 135, 1, 135, 1, 135, 
			1, 135, 1, 135, 1, 135, 1, 136, 1, 136, 1, 136, 1, 136, 1, 136, 1, 136, 
			1, 136, 1, 136, 1, 137, 1, 137, 1, 137, 1, 137, 1, 137, 1, 137, 1, 137, 
			1, 137, 1, 137, 1, 137, 1, 138, 1, 138, 1, 138, 1, 138, 1, 138, 1, 138, 
			1, 138, 1, 138, 1, 138, 1, 138, 1, 138, 1, 139, 1, 139, 1, 139, 1, 139, 
			1, 139, 1, 140, 1, 140, 1, 140, 1, 141, 1, 141, 1, 141, 1, 141, 1, 141, 
			1, 142, 1, 142, 1, 142, 1, 142, 1, 142, 1, 143, 1, 143, 1, 143, 1, 143, 
			1, 143, 1, 143, 1, 143, 1, 143, 1, 143, 1, 143, 1, 143, 1, 144, 1, 144, 
			1, 144, 1, 144, 1, 144, 1, 144, 1, 144, 1, 144, 1, 144, 1, 144, 1, 144, 
			1, 144, 1, 144, 1, 144, 1, 145, 1, 145, 1, 145, 1, 145, 1, 145, 1, 145, 
			1, 145, 1, 145, 1, 145, 1, 145, 1, 145, 1, 145, 1, 146, 1, 146, 1, 146, 
			1, 146, 1, 146, 1, 146, 1, 146, 1, 146, 1, 146, 1, 146, 1, 146, 1, 146, 
			1, 147, 1, 147, 1, 147, 1, 147, 1, 147, 1, 147, 1, 147, 1, 147, 1, 147, 
			1, 147, 1, 147, 1, 147, 1, 147, 1, 147, 1, 147, 1, 148, 1, 148, 1, 148, 
			1, 148, 1, 148, 1, 148, 1, 148, 1, 148, 1, 148, 1, 148, 1, 148, 1, 149, 
			1, 149, 1, 149, 1, 149, 1, 149, 1, 149, 1, 149, 1, 149, 1, 149, 1, 149, 
			1, 149, 1, 150, 1, 150, 1, 150, 1, 150, 1, 150, 1, 150, 1, 150, 1, 150, 
			1, 150, 1, 150, 1, 150, 1, 151, 1, 151, 1, 151, 1, 151, 1, 152, 1, 152, 
			1, 152, 1, 152, 1, 152, 1, 153, 1, 153, 1, 153, 1, 153, 1, 153, 1, 154, 
			1, 154, 1, 154, 1, 154, 1, 154, 1, 154, 1, 154, 1, 154, 1, 155, 1, 155, 
			1, 155, 1, 155, 1, 155, 1, 155, 1, 155, 1, 155, 1, 156, 1, 156, 1, 156, 
			1, 156, 1, 156, 1, 157, 1, 157, 1, 157, 1, 157, 1, 157, 1, 158, 1, 158, 
			1, 158, 1, 158, 1, 158, 1, 158, 1, 159, 1, 159, 1, 159, 1, 159, 1, 159, 
			1, 160, 1, 160, 1, 160, 1, 160, 1, 160, 1, 160, 1, 160, 1, 160, 1, 161, 
			1, 161, 1, 161, 1, 161, 1, 161, 1, 161, 1, 162, 1, 162, 1, 162, 1, 162, 
			1, 162, 1, 162, 1, 162, 1, 162, 1, 162, 1, 162, 1, 162, 1, 163, 1, 163, 
			1, 163, 1, 163, 1, 163, 1, 163, 1, 163, 1, 163, 1, 163, 1, 163, 1, 163, 
			1, 163, 1, 163, 1, 163, 1, 163, 1, 164, 1, 164, 1, 164, 1, 164, 1, 164, 
			1, 164, 1, 164, 1, 164, 1, 164, 1, 164, 1, 164, 1, 165, 1, 165, 1, 165, 
			1, 165, 1, 166, 1, 166, 1, 166, 1, 166, 1, 166, 1, 166, 1, 166, 1, 166, 
			1, 166, 1, 166, 1, 166, 1, 166, 1, 166, 1, 167, 1, 167, 1, 167, 1, 167, 
			1, 168, 1, 168, 1, 168, 1, 168, 1, 168, 1, 168, 1, 168, 1, 168, 1, 168, 
			1, 168, 1, 168, 1, 169, 1, 169, 1, 169, 1, 169, 1, 169, 1, 169, 1, 169, 
			1, 169, 1, 169, 1, 170, 1, 170, 1, 170, 1, 170, 1, 170, 1, 170, 1, 170, 
			1, 171, 1, 171, 1, 171, 1, 171, 1, 171, 1, 171, 1, 171, 1, 171, 1, 171, 
			1, 171, 1, 171, 1, 171, 1, 172, 1, 172, 1, 172, 1, 172, 1, 172, 1, 172, 
			1, 172, 1, 172, 1, 172, 1, 172, 1, 172, 1, 172, 1, 173, 1, 173, 1, 173, 
			1, 173, 1, 174, 1, 174, 1, 174, 1, 174, 1, 174, 1, 174, 1, 174, 1, 174, 
			1, 174, 1, 174, 1, 174, 1, 175, 1, 175, 1, 175, 1, 175, 1, 175, 1, 175, 
			1, 175, 1, 175, 1, 175, 1, 176, 1, 176, 1, 176, 1, 176, 1, 176, 1, 176, 
			1, 176, 1, 177, 1, 177, 1, 177, 1, 177, 1, 177, 1, 177, 1, 178, 1, 178, 
			1, 178, 1, 178, 1, 178, 1, 179, 1, 179, 1, 179, 1, 179, 1, 179, 1, 179, 
			1, 179, 1, 179, 1, 179, 1, 179, 1, 179, 1, 180, 1, 180, 1, 180, 1, 180, 
			1, 180, 1, 180, 1, 180, 1, 181, 1, 181, 1, 181, 1, 181, 1, 182, 1, 182, 
			1, 182, 1, 182, 1, 182, 1, 183, 1, 183, 1, 183, 1, 184, 1, 184, 1, 184, 
			1, 184, 1, 185, 1, 185, 1, 185, 1, 185, 1, 185, 1, 185, 1, 185, 1, 185, 
			1, 186, 1, 186, 1, 186, 1, 186, 1, 186, 1, 186, 1, 187, 1, 187, 1, 187, 
			1, 187, 1, 187, 1, 187, 1, 187, 1, 188, 1, 188, 1, 188, 1, 189, 1, 189, 
			1, 189, 1, 189, 1, 189, 1, 189, 1, 189, 1, 190, 1, 190, 1, 190, 1, 190, 
			1, 190, 1, 190, 1, 190, 1, 190, 1, 190, 1, 190, 1, 190, 1, 190, 1, 190, 
			1, 190, 1, 190, 1, 190, 1, 191, 1, 191, 1, 191, 1, 192, 1, 192, 1, 192, 
			1, 192, 1, 192, 1, 193, 1, 193, 1, 193, 1, 194, 1, 194, 1, 194, 1, 194, 
			1, 194, 1, 194, 1, 195, 1, 195, 1, 195, 1, 195, 1, 195, 1, 195, 1, 195, 
			1, 195, 1, 195, 1, 195, 1, 195, 1, 196, 1, 196, 1, 196, 1, 196, 1, 196, 
			1, 196, 1, 196, 1, 197, 1, 197, 1, 197, 1, 197, 1, 197, 1, 197, 1, 198, 
			1, 198, 1, 198, 1, 198, 1, 198, 1, 199, 1, 199, 1, 199, 1, 199, 1, 199, 
			1, 199, 1, 199, 1, 199, 1, 199, 1, 200, 1, 200, 1, 200, 1, 200, 1, 200, 
			1, 200, 1, 200, 1, 200, 1, 201, 1, 201, 1, 201, 1, 201, 1, 202, 1, 202, 
			1, 202, 1, 202, 1, 202, 1, 202, 1, 202, 1, 202, 1, 202, 1, 202, 1, 203, 
			1, 203, 1, 203, 1, 203, 1, 203, 1, 203, 1, 203, 1, 203, 1, 204, 1, 204, 
			1, 204, 1, 204, 1, 204, 1, 205, 1, 205, 1, 205, 1, 205, 1, 205, 1, 205, 
			1, 205, 1, 205, 1, 206, 1, 206, 1, 206, 1, 206, 1, 206, 1, 206, 1, 206, 
			1, 206, 1, 207, 1, 207, 1, 207, 1, 207, 1, 207, 1, 207, 1, 207, 1, 207, 
			1, 207, 1, 208, 1, 208, 1, 208, 1, 208, 1, 208, 1, 208, 1, 208, 1, 208, 
			1, 208, 1, 208, 1, 209, 1, 209, 1, 209, 1, 209, 1, 209, 1, 209, 1, 209, 
			1, 209, 1, 210, 1, 210, 1, 210, 1, 210, 1, 210, 1, 210, 1, 211, 1, 211, 
			1, 211, 1, 211, 1, 211, 1, 211, 1, 211, 1, 212, 1, 212, 1, 212, 1, 212, 
			1, 212, 1, 212, 1, 212, 1, 212, 1, 213, 1, 213, 1, 213, 1, 213, 1, 213, 
			1, 213, 1, 213, 1, 213, 1, 213, 1, 213, 1, 214, 1, 214, 1, 214, 1, 214, 
			1, 214, 1, 214, 1, 215, 1, 215, 1, 215, 1, 215, 1, 215, 1, 215, 1, 215, 
			1, 216, 1, 216, 1, 216, 1, 216, 1, 217, 1, 217, 1, 217, 1, 217, 1, 217, 
			1, 218, 1, 218, 1, 218, 1, 218, 1, 218, 1, 218, 1, 218, 1, 219, 1, 219, 
			1, 219, 1, 219, 1, 219, 1, 219, 1, 219, 1, 220, 1, 220, 1, 220, 1, 220, 
			1, 220, 1, 220, 1, 220, 1, 221, 1, 221, 1, 221, 1, 221, 1, 222, 1, 222, 
			1, 222, 1, 222, 1, 222, 1, 223, 1, 223, 1, 223, 1, 223, 1, 223, 1, 224, 
			1, 224, 1, 224, 1, 224, 1, 224, 1, 224, 1, 224, 1, 224, 1, 224, 1, 224, 
			1, 225, 1, 225, 1, 225, 1, 225, 1, 226, 1, 226, 1, 226, 1, 226, 1, 226, 
			1, 227, 1, 227, 1, 227, 1, 227, 1, 227, 1, 228, 1, 228, 1, 228, 1, 228, 
			1, 228, 1, 229, 1, 229, 1, 229, 1, 229, 1, 229, 1, 229, 1, 229, 1, 229, 
			1, 229, 1, 229, 1, 230, 1, 230, 1, 230, 1, 230, 1, 230, 1, 230, 1, 230, 
			1, 230, 1, 230, 1, 230, 1, 230, 1, 230, 1, 230, 1, 230, 1, 231, 1, 231, 
			1, 231, 1, 231, 1, 231, 1, 231, 1, 231, 1, 231, 1, 231, 1, 231, 1, 231, 
			1, 231, 1, 231, 1, 231, 1, 231, 1, 231, 1, 232, 1, 232, 1, 232, 1, 233, 
			1, 233, 1, 233, 1, 233, 1, 233, 1, 233, 1, 233, 1, 233, 1, 233, 1, 234, 
			1, 234, 1, 234, 1, 234, 1, 234, 1, 234, 1, 235, 1, 235, 1, 235, 1, 235, 
			1, 235, 1, 236, 1, 236, 1, 236, 1, 236, 1, 236, 1, 236, 1, 237, 1, 237, 
			1, 237, 1, 237, 1, 237, 1, 237, 1, 237, 1, 237, 1, 237, 1, 238, 1, 238, 
			1, 238, 1, 238, 1, 238, 1, 239, 1, 239, 1, 239, 1, 239, 1, 239, 1, 239, 
			1, 239, 1, 239, 1, 239, 1, 239, 1, 240, 1, 240, 1, 240, 1, 240, 1, 240, 
			1, 240, 1, 240, 1, 240, 1, 240, 1, 240, 1, 240, 1, 240, 1, 240, 1, 240, 
			1, 241, 1, 241, 1, 241, 1, 241, 1, 241, 1, 241, 1, 242, 1, 242, 1, 242, 
			1, 242, 1, 242, 1, 242, 1, 242, 1, 243, 1, 243, 1, 243, 1, 243, 1, 243, 
			1, 243, 1, 243, 1, 244, 1, 244, 1, 244, 1, 244, 1, 244, 1, 244, 1, 245, 
			1, 245, 1, 245, 1, 245, 1, 245, 1, 245, 1, 246, 1, 246, 1, 246, 1, 246, 
			1, 246, 1, 246, 1, 246, 1, 247, 1, 247, 1, 247, 1, 247, 1, 247, 1, 248, 
			1, 248, 1, 248, 1, 248, 1, 248, 1, 249, 1, 249, 1, 249, 1, 249, 1, 249, 
			1, 249, 1, 250, 1, 250, 1, 250, 1, 250, 1, 250, 1, 251, 1, 251, 1, 251, 
			1, 251, 1, 251, 1, 251, 1, 251, 1, 252, 1, 252, 1, 252, 1, 252, 1, 252, 
			1, 252, 1, 252, 1, 252, 1, 253, 1, 253, 1, 253, 1, 253, 1, 253, 1, 253, 
			1, 253, 1, 253, 1, 254, 1, 254, 1, 254, 1, 254, 1, 255, 1, 255, 1, 255, 
			1, 255, 1, 255, 1, 255, 1, 255, 1, 256, 1, 256, 1, 256, 1, 256, 1, 256, 
			1, 256, 1, 256, 1, 256, 1, 256, 1, 256, 1, 256, 1, 256, 1, 256, 1, 256, 
			1, 257, 1, 257, 1, 257, 1, 257, 1, 257, 1, 257, 1, 257, 1, 257, 1, 257, 
			1, 257, 1, 257, 1, 258, 1, 258, 1, 258, 1, 258, 1, 258, 1, 258, 1, 258, 
			1, 258, 1, 258, 1, 258, 1, 259, 1, 259, 1, 259, 1, 259, 1, 259, 1, 259, 
			1, 259, 1, 259, 1, 259, 1, 259, 1, 260, 1, 260, 1, 260, 1, 260, 1, 260, 
			1, 260, 1, 261, 1, 261, 1, 261, 1, 261, 1, 261, 1, 261, 1, 261, 1, 261, 
			1, 261, 1, 262, 1, 262, 1, 262, 1, 262, 1, 262, 1, 262, 1, 262, 1, 262, 
			1, 262, 1, 263, 1, 263, 1, 263, 1, 263, 1, 263, 1, 264, 1, 264, 1, 264, 
			1, 264, 1, 264, 1, 264, 1, 265, 1, 265, 1, 265, 1, 265, 1, 265, 1, 266, 
			1, 266, 1, 266, 1, 266, 1, 266, 1, 266, 1, 267, 1, 267, 1, 267, 1, 267, 
			1, 267, 1, 268, 1, 268, 1, 269, 1, 269, 1, 269, 5, 269, 2384, 8, 269, 
			10, 269, 12, 269, 2387, 9, 269, 1, 270, 1, 270, 1, 271, 1, 271, 1, 271, 
			1, 271, 1, 271, 5, 271, 2396, 8, 271, 10, 271, 12, 271, 2399, 9, 271, 
			1, 271, 1, 271, 0, 0, 272, 1, 1, 3, 0, 5, 2, 7, 0, 9, 0, 11, 0, 13, 0, 
			15, 0, 17, 0, 19, 0, 21, 0, 23, 0, 25, 0, 27, 3, 29, 4, 31, 5, 33, 6, 
			35, 7, 37, 8, 39, 9, 41, 0, 43, 0, 45, 10, 47, 11, 49, 0, 51, 0, 53, 
			0, 55, 12, 57, 13, 59, 14, 61, 15, 63, 16, 65, 17, 67, 18, 69, 19, 71, 
			20, 73, 21, 75, 22, 77, 23, 79, 24, 81, 25, 83, 26, 85, 27, 87, 28, 89, 
			29, 91, 30, 93, 31, 95, 32, 97, 33, 99, 34, 101, 35, 103, 36, 105, 37, 
			107, 38, 109, 39, 111, 40, 113, 41, 115, 42, 117, 43, 119, 44, 121, 45, 
			123, 46, 125, 47, 127, 48, 129, 49, 131, 50, 133, 51, 135, 52, 137, 53, 
			139, 54, 141, 55, 143, 56, 145, 57, 147, 58, 149, 59, 151, 60, 153, 61, 
			155, 62, 157, 63, 159, 64, 161, 65, 163, 66, 165, 67, 167, 68, 169, 69, 
			171, 70, 173, 71, 175, 72, 177, 73, 179, 74, 181, 75, 183, 76, 185, 77, 
			187, 78, 189, 79, 191, 80, 193, 81, 195, 82, 197, 83, 199, 84, 201, 85, 
			203, 86, 205, 87, 207, 88, 209, 89, 211, 90, 213, 91, 215, 92, 217, 93, 
			219, 94, 221, 95, 223, 96, 225, 97, 227, 98, 229, 99, 231, 100, 233, 
			101, 235, 102, 237, 103, 239, 104, 241, 105, 243, 106, 245, 107, 247, 
			108, 249, 109, 251, 110, 253, 111, 255, 112, 257, 113, 259, 114, 261, 
			115, 263, 116, 265, 117, 267, 118, 269, 119, 271, 120, 273, 121, 275, 
			122, 277, 123, 279, 124, 281, 125, 283, 126, 285, 127, 287, 128, 289, 
			129, 291, 130, 293, 131, 295, 132, 297, 133, 299, 134, 301, 135, 303, 
			136, 305, 137, 307, 138, 309, 139, 311, 140, 313, 141, 315, 142, 317, 
			143, 319, 144, 321, 145, 323, 146, 325, 147, 327, 148, 329, 149, 331, 
			150, 333, 151, 335, 152, 337, 153, 339, 154, 341, 155, 343, 156, 345, 
			157, 347, 158, 349, 159, 351, 160, 353, 161, 355, 162, 357, 163, 359, 
			164, 361, 165, 363, 166, 365, 167, 367, 168, 369, 169, 371, 170, 373, 
			171, 375, 172, 377, 173, 379, 174, 381, 175, 383, 176, 385, 177, 387, 
			178, 389, 179, 391, 180, 393, 181, 395, 182, 397, 183, 399, 184, 401, 
			185, 403, 186, 405, 187, 407, 188, 409, 189, 411, 190, 413, 191, 415, 
			192, 417, 193, 419, 194, 421, 195, 423, 196, 425, 197, 427, 198, 429, 
			199, 431, 200, 433, 201, 435, 202, 437, 203, 439, 204, 441, 205, 443, 
			206, 445, 207, 447, 208, 449, 209, 451, 210, 453, 211, 455, 212, 457, 
			213, 459, 214, 461, 215, 463, 216, 465, 217, 467, 218, 469, 219, 471, 
			220, 473, 221, 475, 222, 477, 223, 479, 224, 481, 225, 483, 226, 485, 
			227, 487, 228, 489, 229, 491, 230, 493, 231, 495, 232, 497, 233, 499, 
			234, 501, 235, 503, 236, 505, 237, 507, 238, 509, 239, 511, 240, 513, 
			241, 515, 242, 517, 243, 519, 244, 521, 245, 523, 246, 525, 247, 527, 
			248, 529, 249, 531, 250, 533, 251, 535, 252, 537, 0, 539, 253, 541, 0, 
			543, 254, 1, 0, 37, 3, 0, 9, 10, 12, 13, 32, 32, 1, 0, 42, 42, 1, 0, 
			47, 47, 1, 0, 48, 57, 3, 0, 48, 57, 65, 70, 97, 102, 2, 0, 69, 69, 101, 
			101, 2, 0, 43, 43, 45, 45, 2, 0, 76, 76, 108, 108, 2, 0, 70, 70, 102, 
			102, 2, 0, 68, 68, 100, 100, 2, 0, 66, 66, 98, 98, 2, 0, 73, 73, 105, 
			105, 2, 0, 88, 88, 120, 120, 1, 0, 39, 39, 1, 0, 34, 34, 2, 0, 74, 74, 
			106, 106, 7, 0, 34, 34, 39, 39, 98, 98, 102, 102, 110, 110, 114, 114, 
			116, 116, 2, 0, 86, 86, 118, 118, 2, 0, 82, 82, 114, 114, 2, 0, 83, 83, 
			115, 115, 2, 0, 79, 79, 111, 111, 2, 0, 78, 78, 110, 110, 2, 0, 65, 65, 
			97, 97, 2, 0, 84, 84, 116, 116, 2, 0, 85, 85, 117, 117, 2, 0, 75, 75, 
			107, 107, 2, 0, 89, 89, 121, 121, 2, 0, 67, 67, 99, 99, 2, 0, 71, 71, 
			103, 103, 2, 0, 87, 87, 119, 119, 2, 0, 72, 72, 104, 104, 2, 0, 77, 77, 
			109, 109, 2, 0, 80, 80, 112, 112, 2, 0, 81, 81, 113, 113, 2, 0, 90, 90, 
			122, 122, 5, 0, 36, 36, 65, 90, 95, 95, 97, 122, 128, 65534, 1, 0, 96, 
			96, 2426, 0, 1, 1, 0, 0, 0, 0, 5, 1, 0, 0, 0, 0, 27, 1, 0, 0, 0, 0, 29, 
			1, 0, 0, 0, 0, 31, 1, 0, 0, 0, 0, 33, 1, 0, 0, 0, 0, 35, 1, 0, 0, 0, 
			0, 37, 1, 0, 0, 0, 0, 39, 1, 0, 0, 0, 0, 45, 1, 0, 0, 0, 0, 47, 1, 0, 
			0, 0, 0, 55, 1, 0, 0, 0, 0, 57, 1, 0, 0, 0, 0, 59, 1, 0, 0, 0, 0, 61, 
			1, 0, 0, 0, 0, 63, 1, 0, 0, 0, 0, 65, 1, 0, 0, 0, 0, 67, 1, 0, 0, 0, 
			0, 69, 1, 0, 0, 0, 0, 71, 1, 0, 0, 0, 0, 73, 1, 0, 0, 0, 0, 75, 1, 0, 
			0, 0, 0, 77, 1, 0, 0, 0, 0, 79, 1, 0, 0, 0, 0, 81, 1, 0, 0, 0, 0, 83, 
			1, 0, 0, 0, 0, 85, 1, 0, 0, 0, 0, 87, 1, 0, 0, 0, 0, 89, 1, 0, 0, 0, 
			0, 91, 1, 0, 0, 0, 0, 93, 1, 0, 0, 0, 0, 95, 1, 0, 0, 0, 0, 97, 1, 0, 
			0, 0, 0, 99, 1, 0, 0, 0, 0, 101, 1, 0, 0, 0, 0, 103, 1, 0, 0, 0, 0, 105, 
			1, 0, 0, 0, 0, 107, 1, 0, 0, 0, 0, 109, 1, 0, 0, 0, 0, 111, 1, 0, 0, 
			0, 0, 113, 1, 0, 0, 0, 0, 115, 1, 0, 0, 0, 0, 117, 1, 0, 0, 0, 0, 119, 
			1, 0, 0, 0, 0, 121, 1, 0, 0, 0, 0, 123, 1, 0, 0, 0, 0, 125, 1, 0, 0, 
			0, 0, 127, 1, 0, 0, 0, 0, 129, 1, 0, 0, 0, 0, 131, 1, 0, 0, 0, 0, 133, 
			1, 0, 0, 0, 0, 135, 1, 0, 0, 0, 0, 137, 1, 0, 0, 0, 0, 139, 1, 0, 0, 
			0, 0, 141, 1, 0, 0, 0, 0, 143, 1, 0, 0, 0, 0, 145, 1, 0, 0, 0, 0, 147, 
			1, 0, 0, 0, 0, 149, 1, 0, 0, 0, 0, 151, 1, 0, 0, 0, 0, 153, 1, 0, 0, 
			0, 0, 155, 1, 0, 0, 0, 0, 157, 1, 0, 0, 0, 0, 159, 1, 0, 0, 0, 0, 161, 
			1, 0, 0, 0, 0, 163, 1, 0, 0, 0, 0, 165, 1, 0, 0, 0, 0, 167, 1, 0, 0, 
			0, 0, 169, 1, 0, 0, 0, 0, 171, 1, 0, 0, 0, 0, 173, 1, 0, 0, 0, 0, 175, 
			1, 0, 0, 0, 0, 177, 1, 0, 0, 0, 0, 179, 1, 0, 0, 0, 0, 181, 1, 0, 0, 
			0, 0, 183, 1, 0, 0, 0, 0, 185, 1, 0, 0, 0, 0, 187, 1, 0, 0, 0, 0, 189, 
			1, 0, 0, 0, 0, 191, 1, 0, 0, 0, 0, 193, 1, 0, 0, 0, 0, 195, 1, 0, 0, 
			0, 0, 197, 1, 0, 0, 0, 0, 199, 1, 0, 0, 0, 0, 201, 1, 0, 0, 0, 0, 203, 
			1, 0, 0, 0, 0, 205, 1, 0, 0, 0, 0, 207, 1, 0, 0, 0, 0, 209, 1, 0, 0, 
			0, 0, 211, 1, 0, 0, 0, 0, 213, 1, 0, 0, 0, 0, 215, 1, 0, 0, 0, 0, 217, 
			1, 0, 0, 0, 0, 219, 1, 0, 0, 0, 0, 221, 1, 0, 0, 0, 0, 223, 1, 0, 0, 
			0, 0, 225, 1, 0, 0, 0, 0, 227, 1, 0, 0, 0, 0, 229, 1, 0, 0, 0, 0, 231, 
			1, 0, 0, 0, 0, 233, 1, 0, 0, 0, 0, 235, 1, 0, 0, 0, 0, 237, 1, 0, 0, 
			0, 0, 239, 1, 0, 0, 0, 0, 241, 1, 0, 0, 0, 0, 243, 1, 0, 0, 0, 0, 245, 
			1, 0, 0, 0, 0, 247, 1, 0, 0, 0, 0, 249, 1, 0, 0, 0, 0, 251, 1, 0, 0, 
			0, 0, 253, 1, 0, 0, 0, 0, 255, 1, 0, 0, 0, 0, 257, 1, 0, 0, 0, 0, 259, 
			1, 0, 0, 0, 0, 261, 1, 0, 0, 0, 0, 263, 1, 0, 0, 0, 0, 265, 1, 0, 0, 
			0, 0, 267, 1, 0, 0, 0, 0, 269, 1, 0, 0, 0, 0, 271, 1, 0, 0, 0, 0, 273, 
			1, 0, 0, 0, 0, 275, 1, 0, 0, 0, 0, 277, 1, 0, 0, 0, 0, 279, 1, 0, 0, 
			0, 0, 281, 1, 0, 0, 0, 0, 283, 1, 0, 0, 0, 0, 285, 1, 0, 0, 0, 0, 287, 
			1, 0, 0, 0, 0, 289, 1, 0, 0, 0, 0, 291, 1, 0, 0, 0, 0, 293, 1, 0, 0, 
			0, 0, 295, 1, 0, 0, 0, 0, 297, 1, 0, 0, 0, 0, 299, 1, 0, 0, 0, 0, 301, 
			1, 0, 0, 0, 0, 303, 1, 0, 0, 0, 0, 305, 1, 0, 0, 0, 0, 307, 1, 0, 0, 
			0, 0, 309, 1, 0, 0, 0, 0, 311, 1, 0, 0, 0, 0, 313, 1, 0, 0, 0, 0, 315, 
			1, 0, 0, 0, 0, 317, 1, 0, 0, 0, 0, 319, 1, 0, 0, 0, 0, 321, 1, 0, 0, 
			0, 0, 323, 1, 0, 0, 0, 0, 325, 1, 0, 0, 0, 0, 327, 1, 0, 0, 0, 0, 329, 
			1, 0, 0, 0, 0, 331, 1, 0, 0, 0, 0, 333, 1, 0, 0, 0, 0, 335, 1, 0, 0, 
			0, 0, 337, 1, 0, 0, 0, 0, 339, 1, 0, 0, 0, 0, 341, 1, 0, 0, 0, 0, 343, 
			1, 0, 0, 0, 0, 345, 1, 0, 0, 0, 0, 347, 1, 0, 0, 0, 0, 349, 1, 0, 0, 
			0, 0, 351, 1, 0, 0, 0, 0, 353, 1, 0, 0, 0, 0, 355, 1, 0, 0, 0, 0, 357, 
			1, 0, 0, 0, 0, 359, 1, 0, 0, 0, 0, 361, 1, 0, 0, 0, 0, 363, 1, 0, 0, 
			0, 0, 365, 1, 0, 0, 0, 0, 367, 1, 0, 0, 0, 0, 369, 1, 0, 0, 0, 0, 371, 
			1, 0, 0, 0, 0, 373, 1, 0, 0, 0, 0, 375, 1, 0, 0, 0, 0, 377, 1, 0, 0, 
			0, 0, 379, 1, 0, 0, 0, 0, 381, 1, 0, 0, 0, 0, 383, 1, 0, 0, 0, 0, 385, 
			1, 0, 0, 0, 0, 387, 1, 0, 0, 0, 0, 389, 1, 0, 0, 0, 0, 391, 1, 0, 0, 
			0, 0, 393, 1, 0, 0, 0, 0, 395, 1, 0, 0, 0, 0, 397, 1, 0, 0, 0, 0, 399, 
			1, 0, 0, 0, 0, 401, 1, 0, 0, 0, 0, 403, 1, 0, 0, 0, 0, 405, 1, 0, 0, 
			0, 0, 407, 1, 0, 0, 0, 0, 409, 1, 0, 0, 0, 0, 411, 1, 0, 0, 0, 0, 413, 
			1, 0, 0, 0, 0, 415, 1, 0, 0, 0, 0, 417, 1, 0, 0, 0, 0, 419, 1, 0, 0, 
			0, 0, 421, 1, 0, 0, 0, 0, 423, 1, 0, 0, 0, 0, 425, 1, 0, 0, 0, 0, 427, 
			1, 0, 0, 0, 0, 429, 1, 0, 0, 0, 0, 431, 1, 0, 0, 0, 0, 433, 1, 0, 0, 
			0, 0, 435, 1, 0, 0, 0, 0, 437, 1, 0, 0, 0, 0, 439, 1, 0, 0, 0, 0, 441, 
			1, 0, 0, 0, 0, 443, 1, 0, 0, 0, 0, 445, 1, 0, 0, 0, 0, 447, 1, 0, 0, 
			0, 0, 449, 1, 0, 0, 0, 0, 451, 1, 0, 0, 0, 0, 453, 1, 0, 0, 0, 0, 455, 
			1, 0, 0, 0, 0, 457, 1, 0, 0, 0, 0, 459, 1, 0, 0, 0, 0, 461, 1, 0, 0, 
			0, 0, 463, 1, 0, 0, 0, 0, 465, 1, 0, 0, 0, 0, 467, 1, 0, 0, 0, 0, 469, 
			1, 0, 0, 0, 0, 471, 1, 0, 0, 0, 0, 473, 1, 0, 0, 0, 0, 475, 1, 0, 0, 
			0, 0, 477, 1, 0, 0, 0, 0, 479, 1, 0, 0, 0, 0, 481, 1, 0, 0, 0, 0, 483, 
			1, 0, 0, 0, 0, 485, 1, 0, 0, 0, 0, 487, 1, 0, 0, 0, 0, 489, 1, 0, 0, 
			0, 0, 491, 1, 0, 0, 0, 0, 493, 1, 0, 0, 0, 0, 495, 1, 0, 0, 0, 0, 497, 
			1, 0, 0, 0, 0, 499, 1, 0, 0, 0, 0, 501, 1, 0, 0, 0, 0, 503, 1, 0, 0, 
			0, 0, 505, 1, 0, 0, 0, 0, 507, 1, 0, 0, 0, 0, 509, 1, 0, 0, 0, 0, 511, 
			1, 0, 0, 0, 0, 513, 1, 0, 0, 0, 0, 515, 1, 0, 0, 0, 0, 517, 1, 0, 0, 
			0, 0, 519, 1, 0, 0, 0, 0, 521, 1, 0, 0, 0, 0, 523, 1, 0, 0, 0, 0, 525, 
			1, 0, 0, 0, 0, 527, 1, 0, 0, 0, 0, 529, 1, 0, 0, 0, 0, 531, 1, 0, 0, 
			0, 0, 533, 1, 0, 0, 0, 0, 535, 1, 0, 0, 0, 0, 539, 1, 0, 0, 0, 0, 543, 
			1, 0, 0, 0, 1, 546, 1, 0, 0, 0, 3, 552, 1, 0, 0, 0, 5, 554, 1, 0, 0, 
			0, 7, 570, 1, 0, 0, 0, 9, 572, 1, 0, 0, 0, 11, 574, 1, 0, 0, 0, 13, 583, 
			1, 0, 0, 0, 15, 585, 1, 0, 0, 0, 17, 587, 1, 0, 0, 0, 19, 589, 1, 0, 
			0, 0, 21, 592, 1, 0, 0, 0, 23, 596, 1, 0, 0, 0, 25, 636, 1, 0, 0, 0, 
			27, 638, 1, 0, 0, 0, 29, 646, 1, 0, 0, 0, 31, 656, 1, 0, 0, 0, 33, 659, 
			1, 0, 0, 0, 35, 663, 1, 0, 0, 0, 37, 666, 1, 0, 0, 0, 39, 669, 1, 0, 
			0, 0, 41, 679, 1, 0, 0, 0, 43, 681, 1, 0, 0, 0, 45, 683, 1, 0, 0, 0, 
			47, 727, 1, 0, 0, 0, 49, 729, 1, 0, 0, 0, 51, 740, 1, 0, 0, 0, 53, 742, 
			1, 0, 0, 0, 55, 772, 1, 0, 0, 0, 57, 774, 1, 0, 0, 0, 59, 778, 1, 0, 
			0, 0, 61, 781, 1, 0, 0, 0, 63, 784, 1, 0, 0, 0, 65, 792, 1, 0, 0, 0, 
			67, 794, 1, 0, 0, 0, 69, 796, 1, 0, 0, 0, 71, 799, 1, 0, 0, 0, 73, 801, 
			1, 0, 0, 0, 75, 804, 1, 0, 0, 0, 77, 806, 1, 0, 0, 0, 79, 808, 1, 0, 
			0, 0, 81, 810, 1, 0, 0, 0, 83, 812, 1, 0, 0, 0, 85, 814, 1, 0, 0, 0, 
			87, 816, 1, 0, 0, 0, 89, 818, 1, 0, 0, 0, 91, 820, 1, 0, 0, 0, 93, 822, 
			1, 0, 0, 0, 95, 824, 1, 0, 0, 0, 97, 826, 1, 0, 0, 0, 99, 828, 1, 0, 
			0, 0, 101, 830, 1, 0, 0, 0, 103, 832, 1, 0, 0, 0, 105, 834, 1, 0, 0, 
			0, 107, 836, 1, 0, 0, 0, 109, 838, 1, 0, 0, 0, 111, 841, 1, 0, 0, 0, 
			113, 843, 1, 0, 0, 0, 115, 846, 1, 0, 0, 0, 117, 849, 1, 0, 0, 0, 119, 
			857, 1, 0, 0, 0, 121, 867, 1, 0, 0, 0, 123, 877, 1, 0, 0, 0, 125, 880, 
			1, 0, 0, 0, 127, 887, 1, 0, 0, 0, 129, 891, 1, 0, 0, 0, 131, 895, 1, 
			0, 0, 0, 133, 899, 1, 0, 0, 0, 135, 905, 1, 0, 0, 0, 137, 908, 1, 0, 
			0, 0, 139, 912, 1, 0, 0, 0, 141, 916, 1, 0, 0, 0, 143, 924, 1, 0, 0, 
			0, 145, 929, 1, 0, 0, 0, 147, 937, 1, 0, 0, 0, 149, 940, 1, 0, 0, 0, 
			151, 945, 1, 0, 0, 0, 153, 950, 1, 0, 0, 0, 155, 958, 1, 0, 0, 0, 157, 
			965, 1, 0, 0, 0, 159, 973, 1, 0, 0, 0, 161, 985, 1, 0, 0, 0, 163, 994, 
			1, 0, 0, 0, 165, 1005, 1, 0, 0, 0, 167, 1014, 1, 0, 0, 0, 169, 1020, 
			1, 0, 0, 0, 171, 1026, 1, 0, 0, 0, 173, 1031, 1, 0, 0, 0, 175, 1039, 
			1, 0, 0, 0, 177, 1052, 1, 0, 0, 0, 179, 1068, 1, 0, 0, 0, 181, 1081, 
			1, 0, 0, 0, 183, 1099, 1, 0, 0, 0, 185, 1105, 1, 0, 0, 0, 187, 1110, 
			1, 0, 0, 0, 189, 1119, 1, 0, 0, 0, 191, 1123, 1, 0, 0, 0, 193, 1131, 
			1, 0, 0, 0, 195, 1138, 1, 0, 0, 0, 197, 1144, 1, 0, 0, 0, 199, 1149, 
			1, 0, 0, 0, 201, 1158, 1, 0, 0, 0, 203, 1161, 1, 0, 0, 0, 205, 1169, 
			1, 0, 0, 0, 207, 1178, 1, 0, 0, 0, 209, 1183, 1, 0, 0, 0, 211, 1189, 
			1, 0, 0, 0, 213, 1193, 1, 0, 0, 0, 215, 1199, 1, 0, 0, 0, 217, 1205, 
			1, 0, 0, 0, 219, 1211, 1, 0, 0, 0, 221, 1218, 1, 0, 0, 0, 223, 1224, 
			1, 0, 0, 0, 225, 1231, 1, 0, 0, 0, 227, 1239, 1, 0, 0, 0, 229, 1246, 
			1, 0, 0, 0, 231, 1254, 1, 0, 0, 0, 233, 1260, 1, 0, 0, 0, 235, 1267, 
			1, 0, 0, 0, 237, 1273, 1, 0, 0, 0, 239, 1283, 1, 0, 0, 0, 241, 1287, 
			1, 0, 0, 0, 243, 1294, 1, 0, 0, 0, 245, 1299, 1, 0, 0, 0, 247, 1304, 
			1, 0, 0, 0, 249, 1313, 1, 0, 0, 0, 251, 1319, 1, 0, 0, 0, 253, 1326, 
			1, 0, 0, 0, 255, 1333, 1, 0, 0, 0, 257, 1338, 1, 0, 0, 0, 259, 1345, 
			1, 0, 0, 0, 261, 1351, 1, 0, 0, 0, 263, 1354, 1, 0, 0, 0, 265, 1363, 
			1, 0, 0, 0, 267, 1369, 1, 0, 0, 0, 269, 1377, 1, 0, 0, 0, 271, 1383, 
			1, 0, 0, 0, 273, 1390, 1, 0, 0, 0, 275, 1398, 1, 0, 0, 0, 277, 1408, 
			1, 0, 0, 0, 279, 1419, 1, 0, 0, 0, 281, 1424, 1, 0, 0, 0, 283, 1427, 
			1, 0, 0, 0, 285, 1432, 1, 0, 0, 0, 287, 1437, 1, 0, 0, 0, 289, 1448, 
			1, 0, 0, 0, 291, 1462, 1, 0, 0, 0, 293, 1474, 1, 0, 0, 0, 295, 1486, 
			1, 0, 0, 0, 297, 1501, 1, 0, 0, 0, 299, 1512, 1, 0, 0, 0, 301, 1523, 
			1, 0, 0, 0, 303, 1534, 1, 0, 0, 0, 305, 1538, 1, 0, 0, 0, 307, 1543, 
			1, 0, 0, 0, 309, 1548, 1, 0, 0, 0, 311, 1556, 1, 0, 0, 0, 313, 1564, 
			1, 0, 0, 0, 315, 1569, 1, 0, 0, 0, 317, 1574, 1, 0, 0, 0, 319, 1580, 
			1, 0, 0, 0, 321, 1585, 1, 0, 0, 0, 323, 1593, 1, 0, 0, 0, 325, 1599, 
			1, 0, 0, 0, 327, 1610, 1, 0, 0, 0, 329, 1625, 1, 0, 0, 0, 331, 1636, 
			1, 0, 0, 0, 333, 1640, 1, 0, 0, 0, 335, 1653, 1, 0, 0, 0, 337, 1657, 
			1, 0, 0, 0, 339, 1668, 1, 0, 0, 0, 341, 1677, 1, 0, 0, 0, 343, 1684, 
			1, 0, 0, 0, 345, 1696, 1, 0, 0, 0, 347, 1708, 1, 0, 0, 0, 349, 1712, 
			1, 0, 0, 0, 351, 1723, 1, 0, 0, 0, 353, 1732, 1, 0, 0, 0, 355, 1739, 
			1, 0, 0, 0, 357, 1745, 1, 0, 0, 0, 359, 1750, 1, 0, 0, 0, 361, 1761, 
			1, 0, 0, 0, 363, 1768, 1, 0, 0, 0, 365, 1772, 1, 0, 0, 0, 367, 1777, 
			1, 0, 0, 0, 369, 1780, 1, 0, 0, 0, 371, 1784, 1, 0, 0, 0, 373, 1792, 
			1, 0, 0, 0, 375, 1798, 1, 0, 0, 0, 377, 1805, 1, 0, 0, 0, 379, 1808, 
			1, 0, 0, 0, 381, 1815, 1, 0, 0, 0, 383, 1831, 1, 0, 0, 0, 385, 1834, 
			1, 0, 0, 0, 387, 1839, 1, 0, 0, 0, 389, 1842, 1, 0, 0, 0, 391, 1848, 
			1, 0, 0, 0, 393, 1859, 1, 0, 0, 0, 395, 1866, 1, 0, 0, 0, 397, 1872, 
			1, 0, 0, 0, 399, 1877, 1, 0, 0, 0, 401, 1886, 1, 0, 0, 0, 403, 1894, 
			1, 0, 0, 0, 405, 1898, 1, 0, 0, 0, 407, 1908, 1, 0, 0, 0, 409, 1916, 
			1, 0, 0, 0, 411, 1921, 1, 0, 0, 0, 413, 1929, 1, 0, 0, 0, 415, 1937, 
			1, 0, 0, 0, 417, 1946, 1, 0, 0, 0, 419, 1956, 1, 0, 0, 0, 421, 1964, 
			1, 0, 0, 0, 423, 1970, 1, 0, 0, 0, 425, 1977, 1, 0, 0, 0, 427, 1985, 
			1, 0, 0, 0, 429, 1995, 1, 0, 0, 0, 431, 2001, 1, 0, 0, 0, 433, 2008, 
			1, 0, 0, 0, 435, 2012, 1, 0, 0, 0, 437, 2017, 1, 0, 0, 0, 439, 2024, 
			1, 0, 0, 0, 441, 2031, 1, 0, 0, 0, 443, 2038, 1, 0, 0, 0, 445, 2042, 
			1, 0, 0, 0, 447, 2047, 1, 0, 0, 0, 449, 2052, 1, 0, 0, 0, 451, 2062, 
			1, 0, 0, 0, 453, 2066, 1, 0, 0, 0, 455, 2071, 1, 0, 0, 0, 457, 2076, 
			1, 0, 0, 0, 459, 2081, 1, 0, 0, 0, 461, 2091, 1, 0, 0, 0, 463, 2105, 
			1, 0, 0, 0, 465, 2121, 1, 0, 0, 0, 467, 2124, 1, 0, 0, 0, 469, 2133, 
			1, 0, 0, 0, 471, 2139, 1, 0, 0, 0, 473, 2144, 1, 0, 0, 0, 475, 2150, 
			1, 0, 0, 0, 477, 2159, 1, 0, 0, 0, 479, 2164, 1, 0, 0, 0, 481, 2174, 
			1, 0, 0, 0, 483, 2188, 1, 0, 0, 0, 485, 2194, 1, 0, 0, 0, 487, 2201, 
			1, 0, 0, 0, 489, 2208, 1, 0, 0, 0, 491, 2214, 1, 0, 0, 0, 493, 2220, 
			1, 0, 0, 0, 495, 2227, 1, 0, 0, 0, 497, 2232, 1, 0, 0, 0, 499, 2237, 
			1, 0, 0, 0, 501, 2243, 1, 0, 0, 0, 503, 2248, 1, 0, 0, 0, 505, 2255, 
			1, 0, 0, 0, 507, 2263, 1, 0, 0, 0, 509, 2271, 1, 0, 0, 0, 511, 2275, 
			1, 0, 0, 0, 513, 2282, 1, 0, 0, 0, 515, 2296, 1, 0, 0, 0, 517, 2307, 
			1, 0, 0, 0, 519, 2317, 1, 0, 0, 0, 521, 2327, 1, 0, 0, 0, 523, 2333, 
			1, 0, 0, 0, 525, 2342, 1, 0, 0, 0, 527, 2351, 1, 0, 0, 0, 529, 2356, 
			1, 0, 0, 0, 531, 2362, 1, 0, 0, 0, 533, 2367, 1, 0, 0, 0, 535, 2373, 
			1, 0, 0, 0, 537, 2378, 1, 0, 0, 0, 539, 2380, 1, 0, 0, 0, 541, 2388, 
			1, 0, 0, 0, 543, 2390, 1, 0, 0, 0, 545, 547, 3, 3, 1, 0, 546, 545, 1, 
			0, 0, 0, 547, 548, 1, 0, 0, 0, 548, 546, 1, 0, 0, 0, 548, 549, 1, 0, 
			0, 0, 549, 550, 1, 0, 0, 0, 550, 551, 6, 0, 0, 0, 551, 2, 1, 0, 0, 0, 
			552, 553, 7, 0, 0, 0, 553, 4, 1, 0, 0, 0, 554, 555, 5, 47, 0, 0, 555, 
			556, 5, 42, 0, 0, 556, 562, 1, 0, 0, 0, 557, 561, 8, 1, 0, 0, 558, 559, 
			5, 42, 0, 0, 559, 561, 8, 2, 0, 0, 560, 557, 1, 0, 0, 0, 560, 558, 1, 
			0, 0, 0, 561, 564, 1, 0, 0, 0, 562, 560, 1, 0, 0, 0, 562, 563, 1, 0, 
			0, 0, 563, 565, 1, 0, 0, 0, 564, 562, 1, 0, 0, 0, 565, 566, 5, 42, 0, 
			0, 566, 567, 5, 47, 0, 0, 567, 568, 1, 0, 0, 0, 568, 569, 6, 2, 0, 0, 
			569, 6, 1, 0, 0, 0, 570, 571, 7, 3, 0, 0, 571, 8, 1, 0, 0, 0, 572, 573, 
			7, 4, 0, 0, 573, 10, 1, 0, 0, 0, 574, 576, 7, 5, 0, 0, 575, 577, 7, 6, 
			0, 0, 576, 575, 1, 0, 0, 0, 576, 577, 1, 0, 0, 0, 577, 579, 1, 0, 0, 
			0, 578, 580, 3, 7, 3, 0, 579, 578, 1, 0, 0, 0, 580, 581, 1, 0, 0, 0, 
			581, 579, 1, 0, 0, 0, 581, 582, 1, 0, 0, 0, 582, 12, 1, 0, 0, 0, 583, 
			584, 7, 7, 0, 0, 584, 14, 1, 0, 0, 0, 585, 586, 7, 8, 0, 0, 586, 16, 
			1, 0, 0, 0, 587, 588, 7, 9, 0, 0, 588, 18, 1, 0, 0, 0, 589, 590, 7, 10, 
			0, 0, 590, 591, 7, 9, 0, 0, 591, 20, 1, 0, 0, 0, 592, 593, 7, 10, 0, 
			0, 593, 594, 7, 11, 0, 0, 594, 22, 1, 0, 0, 0, 595, 597, 3, 7, 3, 0, 
			596, 595, 1, 0, 0, 0, 597, 598, 1, 0, 0, 0, 598, 596, 1, 0, 0, 0, 598, 
			599, 1, 0, 0, 0, 599, 24, 1, 0, 0, 0, 600, 602, 3, 7, 3, 0, 601, 600, 
			1, 0, 0, 0, 602, 603, 1, 0, 0, 0, 603, 601, 1, 0, 0, 0, 603, 604, 1, 
			0, 0, 0, 604, 605, 1, 0, 0, 0, 605, 609, 5, 46, 0, 0, 606, 608, 3, 7, 
			3, 0, 607, 606, 1, 0, 0, 0, 608, 611, 1, 0, 0, 0, 609, 607, 1, 0, 0, 
			0, 609, 610, 1, 0, 0, 0, 610, 613, 1, 0, 0, 0, 611, 609, 1, 0, 0, 0, 
			612, 614, 3, 11, 5, 0, 613, 612, 1, 0, 0, 0, 613, 614, 1, 0, 0, 0, 614, 
			637, 1, 0, 0, 0, 615, 617, 5, 46, 0, 0, 616, 618, 3, 7, 3, 0, 617, 616, 
			1, 0, 0, 0, 618, 619, 1, 0, 0, 0, 619, 617, 1, 0, 0, 0, 619, 620, 1, 
			0, 0, 0, 620, 622, 1, 0, 0, 0, 621, 623, 3, 11, 5, 0, 622, 621, 1, 0, 
			0, 0, 622, 623, 1, 0, 0, 0, 623, 637, 1, 0, 0, 0, 624, 626, 3, 7, 3, 
			0, 625, 624, 1, 0, 0, 0, 626, 627, 1, 0, 0, 0, 627, 625, 1, 0, 0, 0, 
			627, 628, 1, 0, 0, 0, 628, 629, 1, 0, 0, 0, 629, 630, 3, 11, 5, 0, 630, 
			637, 1, 0, 0, 0, 631, 633, 3, 7, 3, 0, 632, 631, 1, 0, 0, 0, 633, 634, 
			1, 0, 0, 0, 634, 632, 1, 0, 0, 0, 634, 635, 1, 0, 0, 0, 635, 637, 1, 
			0, 0, 0, 636, 601, 1, 0, 0, 0, 636, 615, 1, 0, 0, 0, 636, 625, 1, 0, 
			0, 0, 636, 632, 1, 0, 0, 0, 637, 26, 1, 0, 0, 0, 638, 643, 3, 23, 11, 
			0, 639, 640, 5, 95, 0, 0, 640, 642, 3, 23, 11, 0, 641, 639, 1, 0, 0, 
			0, 642, 645, 1, 0, 0, 0, 643, 641, 1, 0, 0, 0, 643, 644, 1, 0, 0, 0, 
			644, 28, 1, 0, 0, 0, 645, 643, 1, 0, 0, 0, 646, 651, 3, 23, 11, 0, 647, 
			648, 5, 95, 0, 0, 648, 650, 3, 23, 11, 0, 649, 647, 1, 0, 0, 0, 650, 
			653, 1, 0, 0, 0, 651, 649, 1, 0, 0, 0, 651, 652, 1, 0, 0, 0, 652, 654, 
			1, 0, 0, 0, 653, 651, 1, 0, 0, 0, 654, 655, 3, 13, 6, 0, 655, 30, 1, 
			0, 0, 0, 656, 657, 3, 25, 12, 0, 657, 658, 3, 15, 7, 0, 658, 32, 1, 0, 
			0, 0, 659, 661, 3, 25, 12, 0, 660, 662, 3, 17, 8, 0, 661, 660, 1, 0, 
			0, 0, 661, 662, 1, 0, 0, 0, 662, 34, 1, 0, 0, 0, 663, 664, 3, 23, 11, 
			0, 664, 665, 3, 21, 10, 0, 665, 36, 1, 0, 0, 0, 666, 667, 3, 25, 12, 
			0, 667, 668, 3, 19, 9, 0, 668, 38, 1, 0, 0, 0, 669, 670, 5, 48, 0, 0, 
			670, 672, 7, 12, 0, 0, 671, 673, 3, 9, 4, 0, 672, 671, 1, 0, 0, 0, 673, 
			674, 1, 0, 0, 0, 674, 672, 1, 0, 0, 0, 674, 675, 1, 0, 0, 0, 675, 677, 
			1, 0, 0, 0, 676, 678, 3, 13, 6, 0, 677, 676, 1, 0, 0, 0, 677, 678, 1, 
			0, 0, 0, 678, 40, 1, 0, 0, 0, 679, 680, 5, 39, 0, 0, 680, 42, 1, 0, 0, 
			0, 681, 682, 5, 34, 0, 0, 682, 44, 1, 0, 0, 0, 683, 690, 3, 41, 20, 0, 
			684, 685, 3, 41, 20, 0, 685, 686, 3, 41, 20, 0, 686, 689, 1, 0, 0, 0, 
			687, 689, 8, 13, 0, 0, 688, 684, 1, 0, 0, 0, 688, 687, 1, 0, 0, 0, 689, 
			692, 1, 0, 0, 0, 690, 688, 1, 0, 0, 0, 690, 691, 1, 0, 0, 0, 691, 693, 
			1, 0, 0, 0, 692, 690, 1, 0, 0, 0, 693, 694, 3, 41, 20, 0, 694, 46, 1, 
			0, 0, 0, 695, 700, 3, 43, 21, 0, 696, 699, 3, 51, 25, 0, 697, 699, 8, 
			14, 0, 0, 698, 696, 1, 0, 0, 0, 698, 697, 1, 0, 0, 0, 699, 702, 1, 0, 
			0, 0, 700, 698, 1, 0, 0, 0, 700, 701, 1, 0, 0, 0, 701, 703, 1, 0, 0, 
			0, 702, 700, 1, 0, 0, 0, 703, 704, 3, 43, 21, 0, 704, 728, 1, 0, 0, 0, 
			705, 706, 7, 15, 0, 0, 706, 711, 3, 41, 20, 0, 707, 710, 3, 51, 25, 0, 
			708, 710, 8, 13, 0, 0, 709, 707, 1, 0, 0, 0, 709, 708, 1, 0, 0, 0, 710, 
			713, 1, 0, 0, 0, 711, 709, 1, 0, 0, 0, 711, 712, 1, 0, 0, 0, 712, 714, 
			1, 0, 0, 0, 713, 711, 1, 0, 0, 0, 714, 715, 3, 41, 20, 0, 715, 728, 1, 
			0, 0, 0, 716, 717, 7, 15, 0, 0, 717, 722, 3, 43, 21, 0, 718, 721, 3, 
			51, 25, 0, 719, 721, 8, 13, 0, 0, 720, 718, 1, 0, 0, 0, 720, 719, 1, 
			0, 0, 0, 721, 724, 1, 0, 0, 0, 722, 720, 1, 0, 0, 0, 722, 723, 1, 0, 
			0, 0, 723, 725, 1, 0, 0, 0, 724, 722, 1, 0, 0, 0, 725, 726, 3, 43, 21, 
			0, 726, 728, 1, 0, 0, 0, 727, 695, 1, 0, 0, 0, 727, 705, 1, 0, 0, 0, 
			727, 716, 1, 0, 0, 0, 728, 48, 1, 0, 0, 0, 729, 730, 5, 92, 0, 0, 730, 
			50, 1, 0, 0, 0, 731, 732, 3, 49, 24, 0, 732, 733, 7, 16, 0, 0, 733, 741, 
			1, 0, 0, 0, 734, 735, 3, 49, 24, 0, 735, 736, 3, 53, 26, 0, 736, 741, 
			1, 0, 0, 0, 737, 738, 3, 49, 24, 0, 738, 739, 3, 49, 24, 0, 739, 741, 
			1, 0, 0, 0, 740, 731, 1, 0, 0, 0, 740, 734, 1, 0, 0, 0, 740, 737, 1, 
			0, 0, 0, 741, 52, 1, 0, 0, 0, 742, 743, 5, 117, 0, 0, 743, 744, 3, 9, 
			4, 0, 744, 745, 3, 9, 4, 0, 745, 746, 3, 9, 4, 0, 746, 747, 3, 9, 4, 
			0, 747, 54, 1, 0, 0, 0, 748, 749, 7, 12, 0, 0, 749, 755, 3, 41, 20, 0, 
			750, 751, 3, 9, 4, 0, 751, 752, 3, 9, 4, 0, 752, 754, 1, 0, 0, 0, 753, 
			750, 1, 0, 0, 0, 754, 757, 1, 0, 0, 0, 755, 753, 1, 0, 0, 0, 755, 756, 
			1, 0, 0, 0, 756, 758, 1, 0, 0, 0, 757, 755, 1, 0, 0, 0, 758, 759, 3, 
			41, 20, 0, 759, 773, 1, 0, 0, 0, 760, 761, 7, 12, 0, 0, 761, 767, 3, 
			43, 21, 0, 762, 763, 3, 9, 4, 0, 763, 764, 3, 9, 4, 0, 764, 766, 1, 0, 
			0, 0, 765, 762, 1, 0, 0, 0, 766, 769, 1, 0, 0, 0, 767, 765, 1, 0, 0, 
			0, 767, 768, 1, 0, 0, 0, 768, 770, 1, 0, 0, 0, 769, 767, 1, 0, 0, 0, 
			770, 771, 3, 43, 21, 0, 771, 773, 1, 0, 0, 0, 772, 748, 1, 0, 0, 0, 772, 
			760, 1, 0, 0, 0, 773, 56, 1, 0, 0, 0, 774, 775, 5, 123, 0, 0, 775, 776, 
			5, 116, 0, 0, 776, 777, 5, 115, 0, 0, 777, 58, 1, 0, 0, 0, 778, 779, 
			5, 123, 0, 0, 779, 780, 5, 100, 0, 0, 780, 60, 1, 0, 0, 0, 781, 782, 
			5, 123, 0, 0, 782, 783, 5, 116, 0, 0, 783, 62, 1, 0, 0, 0, 784, 785, 
			5, 61, 0, 0, 785, 64, 1, 0, 0, 0, 786, 787, 5, 33, 0, 0, 787, 793, 5, 
			61, 0, 0, 788, 789, 5, 94, 0, 0, 789, 793, 5, 61, 0, 0, 790, 791, 5, 
			60, 0, 0, 791, 793, 5, 62, 0, 0, 792, 786, 1, 0, 0, 0, 792, 788, 1, 0, 
			0, 0, 792, 790, 1, 0, 0, 0, 793, 66, 1, 0, 0, 0, 794, 795, 5, 62, 0, 
			0, 795, 68, 1, 0, 0, 0, 796, 797, 5, 62, 0, 0, 797, 798, 5, 61, 0, 0, 
			798, 70, 1, 0, 0, 0, 799, 800, 5, 60, 0, 0, 800, 72, 1, 0, 0, 0, 801, 
			802, 5, 60, 0, 0, 802, 803, 5, 61, 0, 0, 803, 74, 1, 0, 0, 0, 804, 805, 
			5, 44, 0, 0, 805, 76, 1, 0, 0, 0, 806, 807, 5, 46, 0, 0, 807, 78, 1, 
			0, 0, 0, 808, 809, 5, 40, 0, 0, 809, 80, 1, 0, 0, 0, 810, 811, 5, 41, 
			0, 0, 811, 82, 1, 0, 0, 0, 812, 813, 5, 91, 0, 0, 813, 84, 1, 0, 0, 0, 
			814, 815, 5, 93, 0, 0, 815, 86, 1, 0, 0, 0, 816, 817, 5, 123, 0, 0, 817, 
			88, 1, 0, 0, 0, 818, 819, 5, 125, 0, 0, 819, 90, 1, 0, 0, 0, 820, 821, 
			5, 43, 0, 0, 821, 92, 1, 0, 0, 0, 822, 823, 5, 45, 0, 0, 823, 94, 1, 
			0, 0, 0, 824, 825, 5, 42, 0, 0, 825, 96, 1, 0, 0, 0, 826, 827, 5, 47, 
			0, 0, 827, 98, 1, 0, 0, 0, 828, 829, 5, 37, 0, 0, 829, 100, 1, 0, 0, 
			0, 830, 831, 5, 38, 0, 0, 831, 102, 1, 0, 0, 0, 832, 833, 5, 59, 0, 0, 
			833, 104, 1, 0, 0, 0, 834, 835, 5, 58, 0, 0, 835, 106, 1, 0, 0, 0, 836, 
			837, 5, 124, 0, 0, 837, 108, 1, 0, 0, 0, 838, 839, 5, 124, 0, 0, 839, 
			840, 5, 124, 0, 0, 840, 110, 1, 0, 0, 0, 841, 842, 5, 63, 0, 0, 842, 
			112, 1, 0, 0, 0, 843, 844, 5, 45, 0, 0, 844, 845, 5, 62, 0, 0, 845, 114, 
			1, 0, 0, 0, 846, 847, 7, 11, 0, 0, 847, 848, 7, 9, 0, 0, 848, 116, 1, 
			0, 0, 0, 849, 850, 7, 17, 0, 0, 850, 851, 7, 5, 0, 0, 851, 852, 7, 18, 
			0, 0, 852, 853, 7, 19, 0, 0, 853, 854, 7, 11, 0, 0, 854, 855, 7, 20, 
			0, 0, 855, 856, 7, 21, 0, 0, 856, 118, 1, 0, 0, 0, 857, 858, 7, 17, 0, 
			0, 858, 859, 7, 5, 0, 0, 859, 860, 7, 18, 0, 0, 860, 861, 7, 19, 0, 0, 
			861, 862, 7, 11, 0, 0, 862, 863, 7, 20, 0, 0, 863, 864, 7, 21, 0, 0, 
			864, 865, 7, 5, 0, 0, 865, 866, 7, 9, 0, 0, 866, 120, 1, 0, 0, 0, 867, 
			868, 7, 21, 0, 0, 868, 869, 7, 22, 0, 0, 869, 870, 7, 23, 0, 0, 870, 
			871, 7, 24, 0, 0, 871, 872, 7, 18, 0, 0, 872, 873, 7, 22, 0, 0, 873, 
			874, 7, 7, 0, 0, 874, 875, 7, 11, 0, 0, 875, 876, 7, 9, 0, 0, 876, 122, 
			1, 0, 0, 0, 877, 878, 7, 8, 0, 0, 878, 879, 7, 25, 0, 0, 879, 124, 1, 
			0, 0, 0, 880, 881, 7, 22, 0, 0, 881, 882, 7, 10, 0, 0, 882, 883, 7, 19, 
			0, 0, 883, 884, 7, 5, 0, 0, 884, 885, 7, 21, 0, 0, 885, 886, 7, 23, 0, 
			0, 886, 126, 1, 0, 0, 0, 887, 888, 7, 22, 0, 0, 888, 889, 7, 7, 0, 0, 
			889, 890, 7, 7, 0, 0, 890, 128, 1, 0, 0, 0, 891, 892, 7, 22, 0, 0, 892, 
			893, 7, 21, 0, 0, 893, 894, 7, 9, 0, 0, 894, 130, 1, 0, 0, 0, 895, 896, 
			7, 22, 0, 0, 896, 897, 7, 21, 0, 0, 897, 898, 7, 26, 0, 0, 898, 132, 
			1, 0, 0, 0, 899, 900, 7, 22, 0, 0, 900, 901, 7, 18, 0, 0, 901, 902, 7, 
			18, 0, 0, 902, 903, 7, 22, 0, 0, 903, 904, 7, 26, 0, 0, 904, 134, 1, 
			0, 0, 0, 905, 906, 7, 22, 0, 0, 906, 907, 7, 19, 0, 0, 907, 136, 1, 0, 
			0, 0, 908, 909, 7, 22, 0, 0, 909, 910, 7, 19, 0, 0, 910, 911, 7, 27, 
			0, 0, 911, 138, 1, 0, 0, 0, 912, 913, 7, 22, 0, 0, 913, 914, 7, 17, 0, 
			0, 914, 915, 7, 28, 0, 0, 915, 140, 1, 0, 0, 0, 916, 917, 7, 10, 0, 0, 
			917, 918, 7, 5, 0, 0, 918, 919, 7, 23, 0, 0, 919, 920, 7, 29, 0, 0, 920, 
			921, 7, 5, 0, 0, 921, 922, 7, 5, 0, 0, 922, 923, 7, 21, 0, 0, 923, 142, 
			1, 0, 0, 0, 924, 925, 7, 10, 0, 0, 925, 926, 7, 20, 0, 0, 926, 927, 7, 
			23, 0, 0, 927, 928, 7, 30, 0, 0, 928, 144, 1, 0, 0, 0, 929, 930, 7, 10, 
			0, 0, 930, 931, 7, 18, 0, 0, 931, 932, 7, 5, 0, 0, 932, 933, 7, 22, 0, 
			0, 933, 934, 7, 9, 0, 0, 934, 935, 7, 23, 0, 0, 935, 936, 7, 30, 0, 0, 
			936, 146, 1, 0, 0, 0, 937, 938, 7, 10, 0, 0, 938, 939, 7, 26, 0, 0, 939, 
			148, 1, 0, 0, 0, 940, 941, 7, 27, 0, 0, 941, 942, 7, 22, 0, 0, 942, 943, 
			7, 19, 0, 0, 943, 944, 7, 5, 0, 0, 944, 150, 1, 0, 0, 0, 945, 946, 7, 
			27, 0, 0, 946, 947, 7, 22, 0, 0, 947, 948, 7, 19, 0, 0, 948, 949, 7, 
			23, 0, 0, 949, 152, 1, 0, 0, 0, 950, 951, 7, 27, 0, 0, 951, 952, 7, 20, 
			0, 0, 952, 953, 7, 7, 0, 0, 953, 954, 7, 7, 0, 0, 954, 955, 7, 22, 0, 
			0, 955, 956, 7, 23, 0, 0, 956, 957, 7, 5, 0, 0, 957, 154, 1, 0, 0, 0, 
			958, 959, 7, 27, 0, 0, 959, 960, 7, 20, 0, 0, 960, 961, 7, 7, 0, 0, 961, 
			962, 7, 24, 0, 0, 962, 963, 7, 31, 0, 0, 963, 964, 7, 21, 0, 0, 964, 
			156, 1, 0, 0, 0, 965, 966, 7, 27, 0, 0, 966, 967, 7, 20, 0, 0, 967, 968, 
			7, 7, 0, 0, 968, 969, 7, 24, 0, 0, 969, 970, 7, 31, 0, 0, 970, 971, 7, 
			21, 0, 0, 971, 972, 7, 19, 0, 0, 972, 158, 1, 0, 0, 0, 973, 974, 7, 27, 
			0, 0, 974, 975, 7, 20, 0, 0, 975, 976, 7, 21, 0, 0, 976, 977, 7, 9, 0, 
			0, 977, 978, 7, 11, 0, 0, 978, 979, 7, 23, 0, 0, 979, 980, 7, 11, 0, 
			0, 980, 981, 7, 20, 0, 0, 981, 982, 7, 21, 0, 0, 982, 983, 7, 22, 0, 
			0, 983, 984, 7, 7, 0, 0, 984, 160, 1, 0, 0, 0, 985, 986, 7, 27, 0, 0, 
			986, 987, 7, 20, 0, 0, 987, 988, 7, 21, 0, 0, 988, 989, 7, 8, 0, 0, 989, 
			990, 7, 7, 0, 0, 990, 991, 7, 11, 0, 0, 991, 992, 7, 27, 0, 0, 992, 993, 
			7, 23, 0, 0, 993, 162, 1, 0, 0, 0, 994, 995, 7, 27, 0, 0, 995, 996, 7, 
			20, 0, 0, 996, 997, 7, 21, 0, 0, 997, 998, 7, 19, 0, 0, 998, 999, 7, 
			23, 0, 0, 999, 1000, 7, 18, 0, 0, 1000, 1001, 7, 22, 0, 0, 1001, 1002, 
			7, 11, 0, 0, 1002, 1003, 7, 21, 0, 0, 1003, 1004, 7, 23, 0, 0, 1004, 
			164, 1, 0, 0, 0, 1005, 1006, 7, 27, 0, 0, 1006, 1007, 7, 20, 0, 0, 1007, 
			1008, 7, 21, 0, 0, 1008, 1009, 7, 23, 0, 0, 1009, 1010, 7, 22, 0, 0, 
			1010, 1011, 7, 11, 0, 0, 1011, 1012, 7, 21, 0, 0, 1012, 1013, 7, 19, 
			0, 0, 1013, 166, 1, 0, 0, 0, 1014, 1015, 7, 27, 0, 0, 1015, 1016, 7, 
			20, 0, 0, 1016, 1017, 7, 24, 0, 0, 1017, 1018, 7, 21, 0, 0, 1018, 1019, 
			7, 23, 0, 0, 1019, 168, 1, 0, 0, 0, 1020, 1021, 7, 27, 0, 0, 1021, 1022, 
			7, 18, 0, 0, 1022, 1023, 7, 20, 0, 0, 1023, 1024, 7, 19, 0, 0, 1024, 
			1025, 7, 19, 0, 0, 1025, 170, 1, 0, 0, 0, 1026, 1027, 7, 27, 0, 0, 1027, 
			1028, 7, 24, 0, 0, 1028, 1029, 7, 10, 0, 0, 1029, 1030, 7, 5, 0, 0, 1030, 
			172, 1, 0, 0, 0, 1031, 1032, 7, 27, 0, 0, 1032, 1033, 7, 24, 0, 0, 1033, 
			1034, 7, 18, 0, 0, 1034, 1035, 7, 18, 0, 0, 1035, 1036, 7, 5, 0, 0, 1036, 
			1037, 7, 21, 0, 0, 1037, 1038, 7, 23, 0, 0, 1038, 174, 1, 0, 0, 0, 1039, 
			1040, 7, 27, 0, 0, 1040, 1041, 7, 24, 0, 0, 1041, 1042, 7, 18, 0, 0, 
			1042, 1043, 7, 18, 0, 0, 1043, 1044, 7, 5, 0, 0, 1044, 1045, 7, 21, 0, 
			0, 1045, 1046, 7, 23, 0, 0, 1046, 1047, 5, 95, 0, 0, 1047, 1048, 7, 9, 
			0, 0, 1048, 1049, 7, 22, 0, 0, 1049, 1050, 7, 23, 0, 0, 1050, 1051, 7, 
			5, 0, 0, 1051, 176, 1, 0, 0, 0, 1052, 1053, 7, 27, 0, 0, 1053, 1054, 
			7, 24, 0, 0, 1054, 1055, 7, 18, 0, 0, 1055, 1056, 7, 18, 0, 0, 1056, 
			1057, 7, 5, 0, 0, 1057, 1058, 7, 21, 0, 0, 1058, 1059, 7, 23, 0, 0, 1059, 
			1060, 5, 95, 0, 0, 1060, 1061, 7, 11, 0, 0, 1061, 1062, 7, 21, 0, 0, 
			1062, 1063, 7, 19, 0, 0, 1063, 1064, 7, 23, 0, 0, 1064, 1065, 7, 22, 
			0, 0, 1065, 1066, 7, 21, 0, 0, 1066, 1067, 7, 23, 0, 0, 1067, 178, 1, 
			0, 0, 0, 1068, 1069, 7, 27, 0, 0, 1069, 1070, 7, 24, 0, 0, 1070, 1071, 
			7, 18, 0, 0, 1071, 1072, 7, 18, 0, 0, 1072, 1073, 7, 5, 0, 0, 1073, 1074, 
			7, 21, 0, 0, 1074, 1075, 7, 23, 0, 0, 1075, 1076, 5, 95, 0, 0, 1076, 
			1077, 7, 23, 0, 0, 1077, 1078, 7, 11, 0, 0, 1078, 1079, 7, 31, 0, 0, 
			1079, 1080, 7, 5, 0, 0, 1080, 180, 1, 0, 0, 0, 1081, 1082, 7, 27, 0, 
			0, 1082, 1083, 7, 24, 0, 0, 1083, 1084, 7, 18, 0, 0, 1084, 1085, 7, 18, 
			0, 0, 1085, 1086, 7, 5, 0, 0, 1086, 1087, 7, 21, 0, 0, 1087, 1088, 7, 
			23, 0, 0, 1088, 1089, 5, 95, 0, 0, 1089, 1090, 7, 23, 0, 0, 1090, 1091, 
			7, 11, 0, 0, 1091, 1092, 7, 31, 0, 0, 1092, 1093, 7, 5, 0, 0, 1093, 1094, 
			7, 19, 0, 0, 1094, 1095, 7, 23, 0, 0, 1095, 1096, 7, 22, 0, 0, 1096, 
			1097, 7, 31, 0, 0, 1097, 1098, 7, 32, 0, 0, 1098, 182, 1, 0, 0, 0, 1099, 
			1100, 7, 27, 0, 0, 1100, 1101, 7, 26, 0, 0, 1101, 1102, 7, 27, 0, 0, 
			1102, 1103, 7, 7, 0, 0, 1103, 1104, 7, 5, 0, 0, 1104, 184, 1, 0, 0, 0, 
			1105, 1106, 7, 9, 0, 0, 1106, 1107, 7, 22, 0, 0, 1107, 1108, 7, 23, 0, 
			0, 1108, 1109, 7, 5, 0, 0, 1109, 186, 1, 0, 0, 0, 1110, 1111, 7, 9, 0, 
			0, 1111, 1112, 7, 22, 0, 0, 1112, 1113, 7, 23, 0, 0, 1113, 1114, 7, 5, 
			0, 0, 1114, 1115, 7, 23, 0, 0, 1115, 1116, 7, 11, 0, 0, 1116, 1117, 7, 
			31, 0, 0, 1117, 1118, 7, 5, 0, 0, 1118, 188, 1, 0, 0, 0, 1119, 1120, 
			7, 9, 0, 0, 1120, 1121, 7, 22, 0, 0, 1121, 1122, 7, 26, 0, 0, 1122, 190, 
			1, 0, 0, 0, 1123, 1124, 7, 9, 0, 0, 1124, 1125, 7, 5, 0, 0, 1125, 1126, 
			7, 8, 0, 0, 1126, 1127, 7, 22, 0, 0, 1127, 1128, 7, 24, 0, 0, 1128, 1129, 
			7, 7, 0, 0, 1129, 1130, 7, 23, 0, 0, 1130, 192, 1, 0, 0, 0, 1131, 1132, 
			7, 9, 0, 0, 1132, 1133, 7, 5, 0, 0, 1133, 1134, 7, 7, 0, 0, 1134, 1135, 
			7, 5, 0, 0, 1135, 1136, 7, 23, 0, 0, 1136, 1137, 7, 5, 0, 0, 1137, 194, 
			1, 0, 0, 0, 1138, 1139, 7, 9, 0, 0, 1139, 1140, 7, 5, 0, 0, 1140, 1141, 
			7, 32, 0, 0, 1141, 1142, 7, 23, 0, 0, 1142, 1143, 7, 30, 0, 0, 1143, 
			196, 1, 0, 0, 0, 1144, 1145, 7, 9, 0, 0, 1145, 1146, 7, 5, 0, 0, 1146, 
			1147, 7, 19, 0, 0, 1147, 1148, 7, 27, 0, 0, 1148, 198, 1, 0, 0, 0, 1149, 
			1150, 7, 9, 0, 0, 1150, 1151, 7, 11, 0, 0, 1151, 1152, 7, 19, 0, 0, 1152, 
			1153, 7, 23, 0, 0, 1153, 1154, 7, 11, 0, 0, 1154, 1155, 7, 21, 0, 0, 
			1155, 1156, 7, 27, 0, 0, 1156, 1157, 7, 23, 0, 0, 1157, 200, 1, 0, 0, 
			0, 1158, 1159, 7, 9, 0, 0, 1159, 1160, 7, 20, 0, 0, 1160, 202, 1, 0, 
			0, 0, 1161, 1162, 7, 5, 0, 0, 1162, 1163, 7, 7, 0, 0, 1163, 1164, 7, 
			5, 0, 0, 1164, 1165, 7, 31, 0, 0, 1165, 1166, 7, 5, 0, 0, 1166, 1167, 
			7, 21, 0, 0, 1167, 1168, 7, 23, 0, 0, 1168, 204, 1, 0, 0, 0, 1169, 1170, 
			7, 5, 0, 0, 1170, 1171, 7, 7, 0, 0, 1171, 1172, 7, 5, 0, 0, 1172, 1173, 
			7, 31, 0, 0, 1173, 1174, 7, 5, 0, 0, 1174, 1175, 7, 21, 0, 0, 1175, 1176, 
			7, 23, 0, 0, 1176, 1177, 7, 19, 0, 0, 1177, 206, 1, 0, 0, 0, 1178, 1179, 
			7, 5, 0, 0, 1179, 1180, 7, 7, 0, 0, 1180, 1181, 7, 19, 0, 0, 1181, 1182, 
			7, 5, 0, 0, 1182, 208, 1, 0, 0, 0, 1183, 1184, 7, 5, 0, 0, 1184, 1185, 
			7, 31, 0, 0, 1185, 1186, 7, 32, 0, 0, 1186, 1187, 7, 23, 0, 0, 1187, 
			1188, 7, 26, 0, 0, 1188, 210, 1, 0, 0, 0, 1189, 1190, 7, 5, 0, 0, 1190, 
			1191, 7, 21, 0, 0, 1191, 1192, 7, 9, 0, 0, 1192, 212, 1, 0, 0, 0, 1193, 
			1194, 7, 5, 0, 0, 1194, 1195, 7, 21, 0, 0, 1195, 1196, 7, 23, 0, 0, 1196, 
			1197, 7, 18, 0, 0, 1197, 1198, 7, 26, 0, 0, 1198, 214, 1, 0, 0, 0, 1199, 
			1200, 7, 5, 0, 0, 1200, 1201, 7, 32, 0, 0, 1201, 1202, 7, 20, 0, 0, 1202, 
			1203, 7, 27, 0, 0, 1203, 1204, 7, 30, 0, 0, 1204, 216, 1, 0, 0, 0, 1205, 
			1206, 7, 5, 0, 0, 1206, 1207, 7, 18, 0, 0, 1207, 1208, 7, 18, 0, 0, 1208, 
			1209, 7, 20, 0, 0, 1209, 1210, 7, 18, 0, 0, 1210, 218, 1, 0, 0, 0, 1211, 
			1212, 7, 5, 0, 0, 1212, 1213, 7, 19, 0, 0, 1213, 1214, 7, 27, 0, 0, 1214, 
			1215, 7, 22, 0, 0, 1215, 1216, 7, 32, 0, 0, 1216, 1217, 7, 5, 0, 0, 1217, 
			220, 1, 0, 0, 0, 1218, 1219, 7, 5, 0, 0, 1219, 1220, 7, 17, 0, 0, 1220, 
			1221, 7, 5, 0, 0, 1221, 1222, 7, 18, 0, 0, 1222, 1223, 7, 26, 0, 0, 1223, 
			222, 1, 0, 0, 0, 1224, 1225, 7, 5, 0, 0, 1225, 1226, 7, 12, 0, 0, 1226, 
			1227, 7, 27, 0, 0, 1227, 1228, 7, 5, 0, 0, 1228, 1229, 7, 32, 0, 0, 1229, 
			1230, 7, 23, 0, 0, 1230, 224, 1, 0, 0, 0, 1231, 1232, 7, 5, 0, 0, 1232, 
			1233, 7, 12, 0, 0, 1233, 1234, 7, 27, 0, 0, 1234, 1235, 7, 7, 0, 0, 1235, 
			1236, 7, 24, 0, 0, 1236, 1237, 7, 9, 0, 0, 1237, 1238, 7, 5, 0, 0, 1238, 
			226, 1, 0, 0, 0, 1239, 1240, 7, 5, 0, 0, 1240, 1241, 7, 12, 0, 0, 1241, 
			1242, 7, 11, 0, 0, 1242, 1243, 7, 19, 0, 0, 1243, 1244, 7, 23, 0, 0, 
			1244, 1245, 7, 19, 0, 0, 1245, 228, 1, 0, 0, 0, 1246, 1247, 7, 5, 0, 
			0, 1247, 1248, 7, 12, 0, 0, 1248, 1249, 7, 23, 0, 0, 1249, 1250, 7, 18, 
			0, 0, 1250, 1251, 7, 22, 0, 0, 1251, 1252, 7, 27, 0, 0, 1252, 1253, 7, 
			23, 0, 0, 1253, 230, 1, 0, 0, 0, 1254, 1255, 7, 8, 0, 0, 1255, 1256, 
			7, 5, 0, 0, 1256, 1257, 7, 23, 0, 0, 1257, 1258, 7, 27, 0, 0, 1258, 1259, 
			7, 30, 0, 0, 1259, 232, 1, 0, 0, 0, 1260, 1261, 7, 8, 0, 0, 1261, 1262, 
			7, 11, 0, 0, 1262, 1263, 7, 7, 0, 0, 1263, 1264, 7, 23, 0, 0, 1264, 1265, 
			7, 5, 0, 0, 1265, 1266, 7, 18, 0, 0, 1266, 234, 1, 0, 0, 0, 1267, 1268, 
			7, 8, 0, 0, 1268, 1269, 7, 11, 0, 0, 1269, 1270, 7, 18, 0, 0, 1270, 1271, 
			7, 19, 0, 0, 1271, 1272, 7, 23, 0, 0, 1272, 236, 1, 0, 0, 0, 1273, 1274, 
			7, 8, 0, 0, 1274, 1275, 7, 20, 0, 0, 1275, 1276, 7, 7, 0, 0, 1276, 1277, 
			7, 7, 0, 0, 1277, 1278, 7, 20, 0, 0, 1278, 1279, 7, 29, 0, 0, 1279, 1280, 
			7, 11, 0, 0, 1280, 1281, 7, 21, 0, 0, 1281, 1282, 7, 28, 0, 0, 1282, 
			238, 1, 0, 0, 0, 1283, 1284, 7, 8, 0, 0, 1284, 1285, 7, 20, 0, 0, 1285, 
			1286, 7, 18, 0, 0, 1286, 240, 1, 0, 0, 0, 1287, 1288, 7, 8, 0, 0, 1288, 
			1289, 7, 20, 0, 0, 1289, 1290, 7, 18, 0, 0, 1290, 1291, 7, 31, 0, 0, 
			1291, 1292, 7, 22, 0, 0, 1292, 1293, 7, 23, 0, 0, 1293, 242, 1, 0, 0, 
			0, 1294, 1295, 7, 8, 0, 0, 1295, 1296, 7, 18, 0, 0, 1296, 1297, 7, 20, 
			0, 0, 1297, 1298, 7, 31, 0, 0, 1298, 244, 1, 0, 0, 0, 1299, 1300, 7, 
			8, 0, 0, 1300, 1301, 7, 24, 0, 0, 1301, 1302, 7, 7, 0, 0, 1302, 1303, 
			7, 7, 0, 0, 1303, 246, 1, 0, 0, 0, 1304, 1305, 7, 8, 0, 0, 1305, 1306, 
			7, 24, 0, 0, 1306, 1307, 7, 21, 0, 0, 1307, 1308, 7, 27, 0, 0, 1308, 
			1309, 7, 23, 0, 0, 1309, 1310, 7, 11, 0, 0, 1310, 1311, 7, 20, 0, 0, 
			1311, 1312, 7, 21, 0, 0, 1312, 248, 1, 0, 0, 0, 1313, 1314, 7, 28, 0, 
			0, 1314, 1315, 7, 18, 0, 0, 1315, 1316, 7, 20, 0, 0, 1316, 1317, 7, 24, 
			0, 0, 1317, 1318, 7, 32, 0, 0, 1318, 250, 1, 0, 0, 0, 1319, 1320, 7, 
			28, 0, 0, 1320, 1321, 7, 18, 0, 0, 1321, 1322, 7, 20, 0, 0, 1322, 1323, 
			7, 24, 0, 0, 1323, 1324, 7, 32, 0, 0, 1324, 1325, 7, 19, 0, 0, 1325, 
			252, 1, 0, 0, 0, 1326, 1327, 7, 30, 0, 0, 1327, 1328, 7, 22, 0, 0, 1328, 
			1329, 7, 17, 0, 0, 1329, 1330, 7, 11, 0, 0, 1330, 1331, 7, 21, 0, 0, 
			1331, 1332, 7, 28, 0, 0, 1332, 254, 1, 0, 0, 0, 1333, 1334, 7, 30, 0, 
			0, 1334, 1335, 7, 20, 0, 0, 1335, 1336, 7, 24, 0, 0, 1336, 1337, 7, 18, 
			0, 0, 1337, 256, 1, 0, 0, 0, 1338, 1339, 7, 11, 0, 0, 1339, 1340, 7, 
			28, 0, 0, 1340, 1341, 7, 21, 0, 0, 1341, 1342, 7, 20, 0, 0, 1342, 1343, 
			7, 18, 0, 0, 1343, 1344, 7, 5, 0, 0, 1344, 258, 1, 0, 0, 0, 1345, 1346, 
			7, 11, 0, 0, 1346, 1347, 7, 7, 0, 0, 1347, 1348, 7, 11, 0, 0, 1348, 1349, 
			7, 25, 0, 0, 1349, 1350, 7, 5, 0, 0, 1350, 260, 1, 0, 0, 0, 1351, 1352, 
			7, 11, 0, 0, 1352, 1353, 7, 21, 0, 0, 1353, 262, 1, 0, 0, 0, 1354, 1355, 
			7, 11, 0, 0, 1355, 1356, 7, 21, 0, 0, 1356, 1357, 7, 27, 0, 0, 1357, 
			1358, 7, 7, 0, 0, 1358, 1359, 7, 24, 0, 0, 1359, 1360, 7, 9, 0, 0, 1360, 
			1361, 7, 5, 0, 0, 1361, 1362, 7, 19, 0, 0, 1362, 264, 1, 0, 0, 0, 1363, 
			1364, 7, 11, 0, 0, 1364, 1365, 7, 21, 0, 0, 1365, 1366, 7, 9, 0, 0, 1366, 
			1367, 7, 5, 0, 0, 1367, 1368, 7, 12, 0, 0, 1368, 266, 1, 0, 0, 0, 1369, 
			1370, 7, 11, 0, 0, 1370, 1371, 7, 21, 0, 0, 1371, 1372, 7, 9, 0, 0, 1372, 
			1373, 7, 11, 0, 0, 1373, 1374, 7, 27, 0, 0, 1374, 1375, 7, 5, 0, 0, 1375, 
			1376, 7, 19, 0, 0, 1376, 268, 1, 0, 0, 0, 1377, 1378, 7, 11, 0, 0, 1378, 
			1379, 7, 21, 0, 0, 1379, 1380, 7, 21, 0, 0, 1380, 1381, 7, 5, 0, 0, 1381, 
			1382, 7, 18, 0, 0, 1382, 270, 1, 0, 0, 0, 1383, 1384, 7, 11, 0, 0, 1384, 
			1385, 7, 21, 0, 0, 1385, 1386, 7, 19, 0, 0, 1386, 1387, 7, 5, 0, 0, 1387, 
			1388, 7, 18, 0, 0, 1388, 1389, 7, 23, 0, 0, 1389, 272, 1, 0, 0, 0, 1390, 
			1391, 7, 11, 0, 0, 1391, 1392, 7, 21, 0, 0, 1392, 1393, 7, 19, 0, 0, 
			1393, 1394, 7, 23, 0, 0, 1394, 1395, 7, 22, 0, 0, 1395, 1396, 7, 21, 
			0, 0, 1396, 1397, 7, 23, 0, 0, 1397, 274, 1, 0, 0, 0, 1398, 1399, 7, 
			11, 0, 0, 1399, 1400, 7, 21, 0, 0, 1400, 1401, 7, 23, 0, 0, 1401, 1402, 
			7, 5, 0, 0, 1402, 1403, 7, 18, 0, 0, 1403, 1404, 7, 19, 0, 0, 1404, 1405, 
			7, 5, 0, 0, 1405, 1406, 7, 27, 0, 0, 1406, 1407, 7, 23, 0, 0, 1407, 276, 
			1, 0, 0, 0, 1408, 1409, 7, 11, 0, 0, 1409, 1410, 7, 21, 0, 0, 1410, 1411, 
			7, 23, 0, 0, 1411, 1412, 7, 5, 0, 0, 1412, 1413, 7, 18, 0, 0, 1413, 1414, 
			7, 19, 0, 0, 1414, 1415, 7, 5, 0, 0, 1415, 1416, 7, 27, 0, 0, 1416, 1417, 
			7, 23, 0, 0, 1417, 1418, 7, 19, 0, 0, 1418, 278, 1, 0, 0, 0, 1419, 1420, 
			7, 11, 0, 0, 1420, 1421, 7, 21, 0, 0, 1421, 1422, 7, 23, 0, 0, 1422, 
			1423, 7, 20, 0, 0, 1423, 280, 1, 0, 0, 0, 1424, 1425, 7, 11, 0, 0, 1425, 
			1426, 7, 19, 0, 0, 1426, 282, 1, 0, 0, 0, 1427, 1428, 7, 15, 0, 0, 1428, 
			1429, 7, 20, 0, 0, 1429, 1430, 7, 11, 0, 0, 1430, 1431, 7, 21, 0, 0, 
			1431, 284, 1, 0, 0, 0, 1432, 1433, 7, 15, 0, 0, 1433, 1434, 7, 19, 0, 
			0, 1434, 1435, 7, 20, 0, 0, 1435, 1436, 7, 21, 0, 0, 1436, 286, 1, 0, 
			0, 0, 1437, 1438, 7, 15, 0, 0, 1438, 1439, 7, 19, 0, 0, 1439, 1440, 7, 
			20, 0, 0, 1440, 1441, 7, 21, 0, 0, 1441, 1442, 5, 95, 0, 0, 1442, 1443, 
			7, 22, 0, 0, 1443, 1444, 7, 18, 0, 0, 1444, 1445, 7, 18, 0, 0, 1445, 
			1446, 7, 22, 0, 0, 1446, 1447, 7, 26, 0, 0, 1447, 288, 1, 0, 0, 0, 1448, 
			1449, 7, 15, 0, 0, 1449, 1450, 7, 19, 0, 0, 1450, 1451, 7, 20, 0, 0, 
			1451, 1452, 7, 21, 0, 0, 1452, 1453, 5, 95, 0, 0, 1453, 1454, 7, 22, 
			0, 0, 1454, 1455, 7, 18, 0, 0, 1455, 1456, 7, 18, 0, 0, 1456, 1457, 7, 
			22, 0, 0, 1457, 1458, 7, 26, 0, 0, 1458, 1459, 7, 22, 0, 0, 1459, 1460, 
			7, 28, 0, 0, 1460, 1461, 7, 28, 0, 0, 1461, 290, 1, 0, 0, 0, 1462, 1463, 
			7, 15, 0, 0, 1463, 1464, 7, 19, 0, 0, 1464, 1465, 7, 20, 0, 0, 1465, 
			1466, 7, 21, 0, 0, 1466, 1467, 5, 95, 0, 0, 1467, 1468, 7, 5, 0, 0, 1468, 
			1469, 7, 12, 0, 0, 1469, 1470, 7, 11, 0, 0, 1470, 1471, 7, 19, 0, 0, 
			1471, 1472, 7, 23, 0, 0, 1472, 1473, 7, 19, 0, 0, 1473, 292, 1, 0, 0, 
			0, 1474, 1475, 7, 15, 0, 0, 1475, 1476, 7, 19, 0, 0, 1476, 1477, 7, 20, 
			0, 0, 1477, 1478, 7, 21, 0, 0, 1478, 1479, 5, 95, 0, 0, 1479, 1480, 7, 
			20, 0, 0, 1480, 1481, 7, 10, 0, 0, 1481, 1482, 7, 15, 0, 0, 1482, 1483, 
			7, 5, 0, 0, 1483, 1484, 7, 27, 0, 0, 1484, 1485, 7, 23, 0, 0, 1485, 294, 
			1, 0, 0, 0, 1486, 1487, 7, 15, 0, 0, 1487, 1488, 7, 19, 0, 0, 1488, 1489, 
			7, 20, 0, 0, 1489, 1490, 7, 21, 0, 0, 1490, 1491, 5, 95, 0, 0, 1491, 
			1492, 7, 20, 0, 0, 1492, 1493, 7, 10, 0, 0, 1493, 1494, 7, 15, 0, 0, 
			1494, 1495, 7, 5, 0, 0, 1495, 1496, 7, 27, 0, 0, 1496, 1497, 7, 23, 0, 
			0, 1497, 1498, 7, 22, 0, 0, 1498, 1499, 7, 28, 0, 0, 1499, 1500, 7, 28, 
			0, 0, 1500, 296, 1, 0, 0, 0, 1501, 1502, 7, 15, 0, 0, 1502, 1503, 7, 
			19, 0, 0, 1503, 1504, 7, 20, 0, 0, 1504, 1505, 7, 21, 0, 0, 1505, 1506, 
			5, 95, 0, 0, 1506, 1507, 7, 33, 0, 0, 1507, 1508, 7, 24, 0, 0, 1508, 
			1509, 7, 5, 0, 0, 1509, 1510, 7, 18, 0, 0, 1510, 1511, 7, 26, 0, 0, 1511, 
			298, 1, 0, 0, 0, 1512, 1513, 7, 15, 0, 0, 1513, 1514, 7, 19, 0, 0, 1514, 
			1515, 7, 20, 0, 0, 1515, 1516, 7, 21, 0, 0, 1516, 1517, 5, 95, 0, 0, 
			1517, 1518, 7, 23, 0, 0, 1518, 1519, 7, 22, 0, 0, 1519, 1520, 7, 10, 
			0, 0, 1520, 1521, 7, 7, 0, 0, 1521, 1522, 7, 5, 0, 0, 1522, 300, 1, 0, 
			0, 0, 1523, 1524, 7, 15, 0, 0, 1524, 1525, 7, 19, 0, 0, 1525, 1526, 7, 
			20, 0, 0, 1526, 1527, 7, 21, 0, 0, 1527, 1528, 5, 95, 0, 0, 1528, 1529, 
			7, 17, 0, 0, 1529, 1530, 7, 22, 0, 0, 1530, 1531, 7, 7, 0, 0, 1531, 1532, 
			7, 24, 0, 0, 1532, 1533, 7, 5, 0, 0, 1533, 302, 1, 0, 0, 0, 1534, 1535, 
			7, 25, 0, 0, 1535, 1536, 7, 5, 0, 0, 1536, 1537, 7, 26, 0, 0, 1537, 304, 
			1, 0, 0, 0, 1538, 1539, 7, 25, 0, 0, 1539, 1540, 7, 5, 0, 0, 1540, 1541, 
			7, 26, 0, 0, 1541, 1542, 7, 19, 0, 0, 1542, 306, 1, 0, 0, 0, 1543, 1544, 
			7, 7, 0, 0, 1544, 1545, 7, 22, 0, 0, 1545, 1546, 7, 19, 0, 0, 1546, 1547, 
			7, 23, 0, 0, 1547, 308, 1, 0, 0, 0, 1548, 1549, 7, 7, 0, 0, 1549, 1550, 
			7, 22, 0, 0, 1550, 1551, 7, 23, 0, 0, 1551, 1552, 7, 5, 0, 0, 1552, 1553, 
			7, 18, 0, 0, 1553, 1554, 7, 22, 0, 0, 1554, 1555, 7, 7, 0, 0, 1555, 310, 
			1, 0, 0, 0, 1556, 1557, 7, 7, 0, 0, 1557, 1558, 7, 5, 0, 0, 1558, 1559, 
			7, 22, 0, 0, 1559, 1560, 7, 9, 0, 0, 1560, 1561, 7, 11, 0, 0, 1561, 1562, 
			7, 21, 0, 0, 1562, 1563, 7, 28, 0, 0, 1563, 312, 1, 0, 0, 0, 1564, 1565, 
			7, 7, 0, 0, 1565, 1566, 7, 5, 0, 0, 1566, 1567, 7, 8, 0, 0, 1567, 1568, 
			7, 23, 0, 0, 1568, 314, 1, 0, 0, 0, 1569, 1570, 7, 7, 0, 0, 1570, 1571, 
			7, 11, 0, 0, 1571, 1572, 7, 25, 0, 0, 1572, 1573, 7, 5, 0, 0, 1573, 316, 
			1, 0, 0, 0, 1574, 1575, 7, 7, 0, 0, 1575, 1576, 7, 11, 0, 0, 1576, 1577, 
			7, 31, 0, 0, 1577, 1578, 7, 11, 0, 0, 1578, 1579, 7, 23, 0, 0, 1579, 
			318, 1, 0, 0, 0, 1580, 1581, 7, 7, 0, 0, 1581, 1582, 7, 11, 0, 0, 1582, 
			1583, 7, 19, 0, 0, 1583, 1584, 7, 23, 0, 0, 1584, 320, 1, 0, 0, 0, 1585, 
			1586, 7, 7, 0, 0, 1586, 1587, 7, 11, 0, 0, 1587, 1588, 7, 19, 0, 0, 1588, 
			1589, 7, 23, 0, 0, 1589, 1590, 7, 22, 0, 0, 1590, 1591, 7, 28, 0, 0, 
			1591, 1592, 7, 28, 0, 0, 1592, 322, 1, 0, 0, 0, 1593, 1594, 7, 7, 0, 
			0, 1594, 1595, 7, 20, 0, 0, 1595, 1596, 7, 27, 0, 0, 1596, 1597, 7, 22, 
			0, 0, 1597, 1598, 7, 7, 0, 0, 1598, 324, 1, 0, 0, 0, 1599, 1600, 7, 7, 
			0, 0, 1600, 1601, 7, 20, 0, 0, 1601, 1602, 7, 27, 0, 0, 1602, 1603, 7, 
			22, 0, 0, 1603, 1604, 7, 7, 0, 0, 1604, 1605, 5, 95, 0, 0, 1605, 1606, 
			7, 9, 0, 0, 1606, 1607, 7, 22, 0, 0, 1607, 1608, 7, 23, 0, 0, 1608, 1609, 
			7, 5, 0, 0, 1609, 326, 1, 0, 0, 0, 1610, 1611, 7, 7, 0, 0, 1611, 1612, 
			7, 20, 0, 0, 1612, 1613, 7, 27, 0, 0, 1613, 1614, 7, 22, 0, 0, 1614, 
			1615, 7, 7, 0, 0, 1615, 1616, 5, 95, 0, 0, 1616, 1617, 7, 9, 0, 0, 1617, 
			1618, 7, 22, 0, 0, 1618, 1619, 7, 23, 0, 0, 1619, 1620, 7, 5, 0, 0, 1620, 
			1621, 7, 23, 0, 0, 1621, 1622, 7, 11, 0, 0, 1622, 1623, 7, 31, 0, 0, 
			1623, 1624, 7, 5, 0, 0, 1624, 328, 1, 0, 0, 0, 1625, 1626, 7, 7, 0, 0, 
			1626, 1627, 7, 20, 0, 0, 1627, 1628, 7, 27, 0, 0, 1628, 1629, 7, 22, 
			0, 0, 1629, 1630, 7, 7, 0, 0, 1630, 1631, 5, 95, 0, 0, 1631, 1632, 7, 
			23, 0, 0, 1632, 1633, 7, 11, 0, 0, 1633, 1634, 7, 31, 0, 0, 1634, 1635, 
			7, 5, 0, 0, 1635, 330, 1, 0, 0, 0, 1636, 1637, 7, 31, 0, 0, 1637, 1638, 
			7, 22, 0, 0, 1638, 1639, 7, 32, 0, 0, 1639, 332, 1, 0, 0, 0, 1640, 1641, 
			7, 31, 0, 0, 1641, 1642, 7, 22, 0, 0, 1642, 1643, 7, 23, 0, 0, 1643, 
			1644, 7, 5, 0, 0, 1644, 1645, 7, 18, 0, 0, 1645, 1646, 7, 11, 0, 0, 1646, 
			1647, 7, 22, 0, 0, 1647, 1648, 7, 7, 0, 0, 1648, 1649, 7, 11, 0, 0, 1649, 
			1650, 7, 34, 0, 0, 1650, 1651, 7, 5, 0, 0, 1651, 1652, 7, 9, 0, 0, 1652, 
			334, 1, 0, 0, 0, 1653, 1654, 7, 31, 0, 0, 1654, 1655, 7, 22, 0, 0, 1655, 
			1656, 7, 12, 0, 0, 1656, 336, 1, 0, 0, 0, 1657, 1658, 7, 31, 0, 0, 1658, 
			1659, 7, 22, 0, 0, 1659, 1660, 7, 12, 0, 0, 1660, 1661, 7, 5, 0, 0, 1661, 
			1662, 7, 7, 0, 0, 1662, 1663, 7, 5, 0, 0, 1663, 1664, 7, 31, 0, 0, 1664, 
			1665, 7, 5, 0, 0, 1665, 1666, 7, 21, 0, 0, 1666, 1667, 7, 23, 0, 0, 1667, 
			338, 1, 0, 0, 0, 1668, 1669, 7, 31, 0, 0, 1669, 1670, 7, 22, 0, 0, 1670, 
			1671, 7, 12, 0, 0, 1671, 1672, 7, 11, 0, 0, 1672, 1673, 7, 21, 0, 0, 
			1673, 1674, 7, 9, 0, 0, 1674, 1675, 7, 5, 0, 0, 1675, 1676, 7, 12, 0, 
			0, 1676, 340, 1, 0, 0, 0, 1677, 1678, 7, 31, 0, 0, 1678, 1679, 7, 5, 
			0, 0, 1679, 1680, 7, 31, 0, 0, 1680, 1681, 7, 10, 0, 0, 1681, 1682, 7, 
			5, 0, 0, 1682, 1683, 7, 18, 0, 0, 1683, 342, 1, 0, 0, 0, 1684, 1685, 
			7, 31, 0, 0, 1685, 1686, 7, 11, 0, 0, 1686, 1687, 7, 27, 0, 0, 1687, 
			1688, 7, 18, 0, 0, 1688, 1689, 7, 20, 0, 0, 1689, 1690, 7, 19, 0, 0, 
			1690, 1691, 7, 5, 0, 0, 1691, 1692, 7, 27, 0, 0, 1692, 1693, 7, 20, 0, 
			0, 1693, 1694, 7, 21, 0, 0, 1694, 1695, 7, 9, 0, 0, 1695, 344, 1, 0, 
			0, 0, 1696, 1697, 7, 31, 0, 0, 1697, 1698, 7, 11, 0, 0, 1698, 1699, 7, 
			7, 0, 0, 1699, 1700, 7, 7, 0, 0, 1700, 1701, 7, 11, 0, 0, 1701, 1702, 
			7, 19, 0, 0, 1702, 1703, 7, 5, 0, 0, 1703, 1704, 7, 27, 0, 0, 1704, 1705, 
			7, 20, 0, 0, 1705, 1706, 7, 21, 0, 0, 1706, 1707, 7, 9, 0, 0, 1707, 346, 
			1, 0, 0, 0, 1708, 1709, 7, 31, 0, 0, 1709, 1710, 7, 11, 0, 0, 1710, 1711, 
			7, 21, 0, 0, 1711, 348, 1, 0, 0, 0, 1712, 1713, 7, 31, 0, 0, 1713, 1714, 
			7, 11, 0, 0, 1714, 1715, 7, 21, 0, 0, 1715, 1716, 7, 5, 0, 0, 1716, 1717, 
			7, 7, 0, 0, 1717, 1718, 7, 5, 0, 0, 1718, 1719, 7, 31, 0, 0, 1719, 1720, 
			7, 5, 0, 0, 1720, 1721, 7, 21, 0, 0, 1721, 1722, 7, 23, 0, 0, 1722, 350, 
			1, 0, 0, 0, 1723, 1724, 7, 31, 0, 0, 1724, 1725, 7, 11, 0, 0, 1725, 1726, 
			7, 21, 0, 0, 1726, 1727, 7, 11, 0, 0, 1727, 1728, 7, 21, 0, 0, 1728, 
			1729, 7, 9, 0, 0, 1729, 1730, 7, 5, 0, 0, 1730, 1731, 7, 12, 0, 0, 1731, 
			352, 1, 0, 0, 0, 1732, 1733, 7, 31, 0, 0, 1733, 1734, 7, 11, 0, 0, 1734, 
			1735, 7, 21, 0, 0, 1735, 1736, 7, 24, 0, 0, 1736, 1737, 7, 23, 0, 0, 
			1737, 1738, 7, 5, 0, 0, 1738, 354, 1, 0, 0, 0, 1739, 1740, 7, 31, 0, 
			0, 1740, 1741, 7, 20, 0, 0, 1741, 1742, 7, 21, 0, 0, 1742, 1743, 7, 23, 
			0, 0, 1743, 1744, 7, 30, 0, 0, 1744, 356, 1, 0, 0, 0, 1745, 1746, 7, 
			21, 0, 0, 1746, 1747, 7, 22, 0, 0, 1747, 1748, 7, 31, 0, 0, 1748, 1749, 
			7, 5, 0, 0, 1749, 358, 1, 0, 0, 0, 1750, 1751, 7, 21, 0, 0, 1751, 1752, 
			7, 22, 0, 0, 1752, 1753, 7, 21, 0, 0, 1753, 1754, 7, 20, 0, 0, 1754, 
			1755, 7, 19, 0, 0, 1755, 1756, 7, 5, 0, 0, 1756, 1757, 7, 27, 0, 0, 1757, 
			1758, 7, 20, 0, 0, 1758, 1759, 7, 21, 0, 0, 1759, 1760, 7, 9, 0, 0, 1760, 
			360, 1, 0, 0, 0, 1761, 1762, 7, 21, 0, 0, 1762, 1763, 7, 5, 0, 0, 1763, 
			1764, 7, 19, 0, 0, 1764, 1765, 7, 23, 0, 0, 1765, 1766, 7, 5, 0, 0, 1766, 
			1767, 7, 9, 0, 0, 1767, 362, 1, 0, 0, 0, 1768, 1769, 7, 21, 0, 0, 1769, 
			1770, 7, 5, 0, 0, 1770, 1771, 7, 29, 0, 0, 1771, 364, 1, 0, 0, 0, 1772, 
			1773, 7, 21, 0, 0, 1773, 1774, 7, 5, 0, 0, 1774, 1775, 7, 12, 0, 0, 1775, 
			1776, 7, 23, 0, 0, 1776, 366, 1, 0, 0, 0, 1777, 1778, 7, 21, 0, 0, 1778, 
			1779, 7, 20, 0, 0, 1779, 368, 1, 0, 0, 0, 1780, 1781, 7, 21, 0, 0, 1781, 
			1782, 7, 20, 0, 0, 1782, 1783, 7, 23, 0, 0, 1783, 370, 1, 0, 0, 0, 1784, 
			1785, 7, 21, 0, 0, 1785, 1786, 7, 20, 0, 0, 1786, 1787, 7, 23, 0, 0, 
			1787, 1788, 7, 30, 0, 0, 1788, 1789, 7, 11, 0, 0, 1789, 1790, 7, 21, 
			0, 0, 1790, 1791, 7, 28, 0, 0, 1791, 372, 1, 0, 0, 0, 1792, 1793, 7, 
			21, 0, 0, 1793, 1794, 7, 24, 0, 0, 1794, 1795, 7, 7, 0, 0, 1795, 1796, 
			7, 7, 0, 0, 1796, 1797, 7, 19, 0, 0, 1797, 374, 1, 0, 0, 0, 1798, 1799, 
			7, 20, 0, 0, 1799, 1800, 7, 10, 0, 0, 1800, 1801, 7, 15, 0, 0, 1801, 
			1802, 7, 5, 0, 0, 1802, 1803, 7, 27, 0, 0, 1803, 1804, 7, 23, 0, 0, 1804, 
			376, 1, 0, 0, 0, 1805, 1806, 7, 20, 0, 0, 1806, 1807, 7, 8, 0, 0, 1807, 
			378, 1, 0, 0, 0, 1808, 1809, 7, 20, 0, 0, 1809, 1810, 7, 8, 0, 0, 1810, 
			1811, 7, 8, 0, 0, 1811, 1812, 7, 19, 0, 0, 1812, 1813, 7, 5, 0, 0, 1813, 
			1814, 7, 23, 0, 0, 1814, 380, 1, 0, 0, 0, 1815, 1816, 7, 20, 0, 0, 1816, 
			1817, 7, 8, 0, 0, 1817, 1818, 7, 8, 0, 0, 1818, 1819, 7, 19, 0, 0, 1819, 
			1820, 7, 5, 0, 0, 1820, 1821, 7, 23, 0, 0, 1821, 1822, 5, 95, 0, 0, 1822, 
			1823, 7, 9, 0, 0, 1823, 1824, 7, 22, 0, 0, 1824, 1825, 7, 23, 0, 0, 1825, 
			1826, 7, 5, 0, 0, 1826, 1827, 7, 23, 0, 0, 1827, 1828, 7, 11, 0, 0, 1828, 
			1829, 7, 31, 0, 0, 1829, 1830, 7, 5, 0, 0, 1830, 382, 1, 0, 0, 0, 1831, 
			1832, 7, 20, 0, 0, 1832, 1833, 7, 21, 0, 0, 1833, 384, 1, 0, 0, 0, 1834, 
			1835, 7, 20, 0, 0, 1835, 1836, 7, 21, 0, 0, 1836, 1837, 7, 7, 0, 0, 1837, 
			1838, 7, 26, 0, 0, 1838, 386, 1, 0, 0, 0, 1839, 1840, 7, 20, 0, 0, 1840, 
			1841, 7, 18, 0, 0, 1841, 388, 1, 0, 0, 0, 1842, 1843, 7, 20, 0, 0, 1843, 
			1844, 7, 18, 0, 0, 1844, 1845, 7, 9, 0, 0, 1845, 1846, 7, 5, 0, 0, 1846, 
			1847, 7, 18, 0, 0, 1847, 390, 1, 0, 0, 0, 1848, 1849, 7, 20, 0, 0, 1849, 
			1850, 7, 18, 0, 0, 1850, 1851, 7, 9, 0, 0, 1851, 1852, 7, 11, 0, 0, 1852, 
			1853, 7, 21, 0, 0, 1853, 1854, 7, 22, 0, 0, 1854, 1855, 7, 7, 0, 0, 1855, 
			1856, 7, 11, 0, 0, 1856, 1857, 7, 23, 0, 0, 1857, 1858, 7, 26, 0, 0, 
			1858, 392, 1, 0, 0, 0, 1859, 1860, 7, 20, 0, 0, 1860, 1861, 7, 23, 0, 
			0, 1861, 1862, 7, 30, 0, 0, 1862, 1863, 7, 5, 0, 0, 1863, 1864, 7, 18, 
			0, 0, 1864, 1865, 7, 19, 0, 0, 1865, 394, 1, 0, 0, 0, 1866, 1867, 7, 
			20, 0, 0, 1867, 1868, 7, 24, 0, 0, 1868, 1869, 7, 23, 0, 0, 1869, 1870, 
			7, 5, 0, 0, 1870, 1871, 7, 18, 0, 0, 1871, 396, 1, 0, 0, 0, 1872, 1873, 
			7, 20, 0, 0, 1873, 1874, 7, 17, 0, 0, 1874, 1875, 7, 5, 0, 0, 1875, 1876, 
			7, 18, 0, 0, 1876, 398, 1, 0, 0, 0, 1877, 1878, 7, 20, 0, 0, 1878, 1879, 
			7, 17, 0, 0, 1879, 1880, 7, 5, 0, 0, 1880, 1881, 7, 18, 0, 0, 1881, 1882, 
			7, 8, 0, 0, 1882, 1883, 7, 7, 0, 0, 1883, 1884, 7, 20, 0, 0, 1884, 1885, 
			7, 29, 0, 0, 1885, 400, 1, 0, 0, 0, 1886, 1887, 7, 20, 0, 0, 1887, 1888, 
			7, 17, 0, 0, 1888, 1889, 7, 5, 0, 0, 1889, 1890, 7, 18, 0, 0, 1890, 1891, 
			7, 7, 0, 0, 1891, 1892, 7, 22, 0, 0, 1892, 1893, 7, 26, 0, 0, 1893, 402, 
			1, 0, 0, 0, 1894, 1895, 7, 32, 0, 0, 1895, 1896, 7, 22, 0, 0, 1896, 1897, 
			7, 9, 0, 0, 1897, 404, 1, 0, 0, 0, 1898, 1899, 7, 32, 0, 0, 1899, 1900, 
			7, 22, 0, 0, 1900, 1901, 7, 18, 0, 0, 1901, 1902, 7, 23, 0, 0, 1902, 
			1903, 7, 11, 0, 0, 1903, 1904, 7, 23, 0, 0, 1904, 1905, 7, 11, 0, 0, 
			1905, 1906, 7, 20, 0, 0, 1906, 1907, 7, 21, 0, 0, 1907, 406, 1, 0, 0, 
			0, 1908, 1909, 7, 32, 0, 0, 1909, 1910, 7, 22, 0, 0, 1910, 1911, 7, 19, 
			0, 0, 1911, 1912, 7, 19, 0, 0, 1912, 1913, 7, 11, 0, 0, 1913, 1914, 7, 
			21, 0, 0, 1914, 1915, 7, 28, 0, 0, 1915, 408, 1, 0, 0, 0, 1916, 1917, 
			7, 32, 0, 0, 1917, 1918, 7, 22, 0, 0, 1918, 1919, 7, 23, 0, 0, 1919, 
			1920, 7, 30, 0, 0, 1920, 410, 1, 0, 0, 0, 1921, 1922, 7, 32, 0, 0, 1922, 
			1923, 7, 5, 0, 0, 1923, 1924, 7, 18, 0, 0, 1924, 1925, 7, 27, 0, 0, 1925, 
			1926, 7, 5, 0, 0, 1926, 1927, 7, 21, 0, 0, 1927, 1928, 7, 23, 0, 0, 1928, 
			412, 1, 0, 0, 0, 1929, 1930, 7, 32, 0, 0, 1930, 1931, 7, 7, 0, 0, 1931, 
			1932, 7, 22, 0, 0, 1932, 1933, 7, 27, 0, 0, 1933, 1934, 7, 11, 0, 0, 
			1934, 1935, 7, 21, 0, 0, 1935, 1936, 7, 28, 0, 0, 1936, 414, 1, 0, 0, 
			0, 1937, 1938, 7, 32, 0, 0, 1938, 1939, 7, 20, 0, 0, 1939, 1940, 7, 19, 
			0, 0, 1940, 1941, 7, 11, 0, 0, 1941, 1942, 7, 23, 0, 0, 1942, 1943, 7, 
			11, 0, 0, 1943, 1944, 7, 20, 0, 0, 1944, 1945, 7, 21, 0, 0, 1945, 416, 
			1, 0, 0, 0, 1946, 1947, 7, 32, 0, 0, 1947, 1948, 7, 18, 0, 0, 1948, 1949, 
			7, 5, 0, 0, 1949, 1950, 7, 27, 0, 0, 1950, 1951, 7, 5, 0, 0, 1951, 1952, 
			7, 9, 0, 0, 1952, 1953, 7, 11, 0, 0, 1953, 1954, 7, 21, 0, 0, 1954, 1955, 
			7, 28, 0, 0, 1955, 418, 1, 0, 0, 0, 1956, 1957, 7, 33, 0, 0, 1957, 1958, 
			7, 24, 0, 0, 1958, 1959, 7, 22, 0, 0, 1959, 1960, 7, 18, 0, 0, 1960, 
			1961, 7, 23, 0, 0, 1961, 1962, 7, 5, 0, 0, 1962, 1963, 7, 18, 0, 0, 1963, 
			420, 1, 0, 0, 0, 1964, 1965, 7, 18, 0, 0, 1965, 1966, 7, 22, 0, 0, 1966, 
			1967, 7, 21, 0, 0, 1967, 1968, 7, 28, 0, 0, 1968, 1969, 7, 5, 0, 0, 1969, 
			422, 1, 0, 0, 0, 1970, 1971, 7, 18, 0, 0, 1971, 1972, 7, 5, 0, 0, 1972, 
			1973, 7, 28, 0, 0, 1973, 1974, 7, 5, 0, 0, 1974, 1975, 7, 12, 0, 0, 1975, 
			1976, 7, 32, 0, 0, 1976, 424, 1, 0, 0, 0, 1977, 1978, 7, 18, 0, 0, 1978, 
			1979, 7, 5, 0, 0, 1979, 1980, 7, 19, 0, 0, 1980, 1981, 7, 32, 0, 0, 1981, 
			1982, 7, 5, 0, 0, 1982, 1983, 7, 27, 0, 0, 1983, 1984, 7, 23, 0, 0, 1984, 
			426, 1, 0, 0, 0, 1985, 1986, 7, 18, 0, 0, 1986, 1987, 7, 5, 0, 0, 1987, 
			1988, 7, 23, 0, 0, 1988, 1989, 7, 24, 0, 0, 1989, 1990, 7, 18, 0, 0, 
			1990, 1991, 7, 21, 0, 0, 1991, 1992, 7, 11, 0, 0, 1992, 1993, 7, 21, 
			0, 0, 1993, 1994, 7, 28, 0, 0, 1994, 428, 1, 0, 0, 0, 1995, 1996, 7, 
			18, 0, 0, 1996, 1997, 7, 11, 0, 0, 1997, 1998, 7, 28, 0, 0, 1998, 1999, 
			7, 30, 0, 0, 1999, 2000, 7, 23, 0, 0, 2000, 430, 1, 0, 0, 0, 2001, 2002, 
			7, 18, 0, 0, 2002, 2003, 7, 20, 0, 0, 2003, 2004, 7, 7, 0, 0, 2004, 2005, 
			7, 7, 0, 0, 2005, 2006, 7, 24, 0, 0, 2006, 2007, 7, 32, 0, 0, 2007, 432, 
			1, 0, 0, 0, 2008, 2009, 7, 18, 0, 0, 2009, 2010, 7, 20, 0, 0, 2010, 2011, 
			7, 29, 0, 0, 2011, 434, 1, 0, 0, 0, 2012, 2013, 7, 18, 0, 0, 2013, 2014, 
			7, 20, 0, 0, 2014, 2015, 7, 29, 0, 0, 2015, 2016, 7, 19, 0, 0, 2016, 
			436, 1, 0, 0, 0, 2017, 2018, 7, 19, 0, 0, 2018, 2019, 7, 5, 0, 0, 2019, 
			2020, 7, 22, 0, 0, 2020, 2021, 7, 18, 0, 0, 2021, 2022, 7, 27, 0, 0, 
			2022, 2023, 7, 30, 0, 0, 2023, 438, 1, 0, 0, 0, 2024, 2025, 7, 19, 0, 
			0, 2025, 2026, 7, 5, 0, 0, 2026, 2027, 7, 27, 0, 0, 2027, 2028, 7, 20, 
			0, 0, 2028, 2029, 7, 21, 0, 0, 2029, 2030, 7, 9, 0, 0, 2030, 440, 1, 
			0, 0, 0, 2031, 2032, 7, 19, 0, 0, 2032, 2033, 7, 5, 0, 0, 2033, 2034, 
			7, 7, 0, 0, 2034, 2035, 7, 5, 0, 0, 2035, 2036, 7, 27, 0, 0, 2036, 2037, 
			7, 23, 0, 0, 2037, 442, 1, 0, 0, 0, 2038, 2039, 7, 19, 0, 0, 2039, 2040, 
			7, 5, 0, 0, 2040, 2041, 7, 23, 0, 0, 2041, 444, 1, 0, 0, 0, 2042, 2043, 
			7, 19, 0, 0, 2043, 2044, 7, 11, 0, 0, 2044, 2045, 7, 34, 0, 0, 2045, 
			2046, 7, 5, 0, 0, 2046, 446, 1, 0, 0, 0, 2047, 2048, 7, 19, 0, 0, 2048, 
			2049, 7, 20, 0, 0, 2049, 2050, 7, 31, 0, 0, 2050, 2051, 7, 5, 0, 0, 2051, 
			448, 1, 0, 0, 0, 2052, 2053, 7, 19, 0, 0, 2053, 2054, 7, 24, 0, 0, 2054, 
			2055, 7, 10, 0, 0, 2055, 2056, 7, 19, 0, 0, 2056, 2057, 7, 23, 0, 0, 
			2057, 2058, 7, 18, 0, 0, 2058, 2059, 7, 11, 0, 0, 2059, 2060, 7, 21, 
			0, 0, 2060, 2061, 7, 28, 0, 0, 2061, 450, 1, 0, 0, 0, 2062, 2063, 7, 
			19, 0, 0, 2063, 2064, 7, 24, 0, 0, 2064, 2065, 7, 31, 0, 0, 2065, 452, 
			1, 0, 0, 0, 2066, 2067, 7, 23, 0, 0, 2067, 2068, 7, 30, 0, 0, 2068, 2069, 
			7, 5, 0, 0, 2069, 2070, 7, 21, 0, 0, 2070, 454, 1, 0, 0, 0, 2071, 2072, 
			7, 23, 0, 0, 2072, 2073, 7, 11, 0, 0, 2073, 2074, 7, 5, 0, 0, 2074, 2075, 
			7, 19, 0, 0, 2075, 456, 1, 0, 0, 0, 2076, 2077, 7, 23, 0, 0, 2077, 2078, 
			7, 11, 0, 0, 2078, 2079, 7, 31, 0, 0, 2079, 2080, 7, 5, 0, 0, 2080, 458, 
			1, 0, 0, 0, 2081, 2082, 7, 23, 0, 0, 2082, 2083, 7, 11, 0, 0, 2083, 2084, 
			7, 31, 0, 0, 2084, 2085, 7, 5, 0, 0, 2085, 2086, 7, 19, 0, 0, 2086, 2087, 
			7, 23, 0, 0, 2087, 2088, 7, 22, 0, 0, 2088, 2089, 7, 31, 0, 0, 2089, 
			2090, 7, 32, 0, 0, 2090, 460, 1, 0, 0, 0, 2091, 2092, 7, 23, 0, 0, 2092, 
			2093, 7, 11, 0, 0, 2093, 2094, 7, 31, 0, 0, 2094, 2095, 7, 5, 0, 0, 2095, 
			2096, 7, 34, 0, 0, 2096, 2097, 7, 20, 0, 0, 2097, 2098, 7, 21, 0, 0, 
			2098, 2099, 7, 5, 0, 0, 2099, 2100, 5, 95, 0, 0, 2100, 2101, 7, 30, 0, 
			0, 2101, 2102, 7, 20, 0, 0, 2102, 2103, 7, 24, 0, 0, 2103, 2104, 7, 18, 
			0, 0, 2104, 462, 1, 0, 0, 0, 2105, 2106, 7, 23, 0, 0, 2106, 2107, 7, 
			11, 0, 0, 2107, 2108, 7, 31, 0, 0, 2108, 2109, 7, 5, 0, 0, 2109, 2110, 
			7, 34, 0, 0, 2110, 2111, 7, 20, 0, 0, 2111, 2112, 7, 21, 0, 0, 2112, 
			2113, 7, 5, 0, 0, 2113, 2114, 5, 95, 0, 0, 2114, 2115, 7, 31, 0, 0, 2115, 
			2116, 7, 11, 0, 0, 2116, 2117, 7, 21, 0, 0, 2117, 2118, 7, 24, 0, 0, 
			2118, 2119, 7, 23, 0, 0, 2119, 2120, 7, 5, 0, 0, 2120, 464, 1, 0, 0, 
			0, 2121, 2122, 7, 23, 0, 0, 2122, 2123, 7, 20, 0, 0, 2123, 466, 1, 0, 
			0, 0, 2124, 2125, 7, 23, 0, 0, 2125, 2126, 7, 18, 0, 0, 2126, 2127, 7, 
			22, 0, 0, 2127, 2128, 7, 11, 0, 0, 2128, 2129, 7, 7, 0, 0, 2129, 2130, 
			7, 11, 0, 0, 2130, 2131, 7, 21, 0, 0, 2131, 2132, 7, 28, 0, 0, 2132, 
			468, 1, 0, 0, 0, 2133, 2134, 7, 23, 0, 0, 2134, 2135, 7, 18, 0, 0, 2135, 
			2136, 7, 5, 0, 0, 2136, 2137, 7, 22, 0, 0, 2137, 2138, 7, 23, 0, 0, 2138, 
			470, 1, 0, 0, 0, 2139, 2140, 7, 23, 0, 0, 2140, 2141, 7, 18, 0, 0, 2141, 
			2142, 7, 11, 0, 0, 2142, 2143, 7, 31, 0, 0, 2143, 472, 1, 0, 0, 0, 2144, 
			2145, 7, 23, 0, 0, 2145, 2146, 7, 18, 0, 0, 2146, 2147, 7, 24, 0, 0, 
			2147, 2148, 7, 21, 0, 0, 2148, 2149, 7, 27, 0, 0, 2149, 474, 1, 0, 0, 
			0, 2150, 2151, 7, 23, 0, 0, 2151, 2152, 7, 18, 0, 0, 2152, 2153, 7, 24, 
			0, 0, 2153, 2154, 7, 21, 0, 0, 2154, 2155, 7, 27, 0, 0, 2155, 2156, 7, 
			22, 0, 0, 2156, 2157, 7, 23, 0, 0, 2157, 2158, 7, 5, 0, 0, 2158, 476, 
			1, 0, 0, 0, 2159, 2160, 7, 23, 0, 0, 2160, 2161, 7, 26, 0, 0, 2161, 2162, 
			7, 32, 0, 0, 2162, 2163, 7, 5, 0, 0, 2163, 478, 1, 0, 0, 0, 2164, 2165, 
			7, 24, 0, 0, 2165, 2166, 7, 21, 0, 0, 2166, 2167, 7, 10, 0, 0, 2167, 
			2168, 7, 20, 0, 0, 2168, 2169, 7, 24, 0, 0, 2169, 2170, 7, 21, 0, 0, 
			2170, 2171, 7, 9, 0, 0, 2171, 2172, 7, 5, 0, 0, 2172, 2173, 7, 9, 0, 
			0, 2173, 480, 1, 0, 0, 0, 2174, 2175, 7, 24, 0, 0, 2175, 2176, 7, 21, 
			0, 0, 2176, 2177, 7, 27, 0, 0, 2177, 2178, 7, 20, 0, 0, 2178, 2179, 7, 
			21, 0, 0, 2179, 2180, 7, 9, 0, 0, 2180, 2181, 7, 11, 0, 0, 2181, 2182, 
			7, 23, 0, 0, 2182, 2183, 7, 11, 0, 0, 2183, 2184, 7, 20, 0, 0, 2184, 
			2185, 7, 21, 0, 0, 2185, 2186, 7, 22, 0, 0, 2186, 2187, 7, 7, 0, 0, 2187, 
			482, 1, 0, 0, 0, 2188, 2189, 7, 24, 0, 0, 2189, 2190, 7, 21, 0, 0, 2190, 
			2191, 7, 11, 0, 0, 2191, 2192, 7, 20, 0, 0, 2192, 2193, 7, 21, 0, 0, 
			2193, 484, 1, 0, 0, 0, 2194, 2195, 7, 24, 0, 0, 2195, 2196, 7, 21, 0, 
			0, 2196, 2197, 7, 11, 0, 0, 2197, 2198, 7, 33, 0, 0, 2198, 2199, 7, 24, 
			0, 0, 2199, 2200, 7, 5, 0, 0, 2200, 486, 1, 0, 0, 0, 2201, 2202, 7, 24, 
			0, 0, 2202, 2203, 7, 32, 0, 0, 2203, 2204, 7, 9, 0, 0, 2204, 2205, 7, 
			22, 0, 0, 2205, 2206, 7, 23, 0, 0, 2206, 2207, 7, 5, 0, 0, 2207, 488, 
			1, 0, 0, 0, 2208, 2209, 7, 24, 0, 0, 2209, 2210, 7, 19, 0, 0, 2210, 2211, 
			7, 11, 0, 0, 2211, 2212, 7, 21, 0, 0, 2212, 2213, 7, 28, 0, 0, 2213, 
			490, 1, 0, 0, 0, 2214, 2215, 7, 17, 0, 0, 2215, 2216, 7, 22, 0, 0, 2216, 
			2217, 7, 7, 0, 0, 2217, 2218, 7, 24, 0, 0, 2218, 2219, 7, 5, 0, 0, 2219, 
			492, 1, 0, 0, 0, 2220, 2221, 7, 17, 0, 0, 2221, 2222, 7, 22, 0, 0, 2222, 
			2223, 7, 7, 0, 0, 2223, 2224, 7, 24, 0, 0, 2224, 2225, 7, 5, 0, 0, 2225, 
			2226, 7, 19, 0, 0, 2226, 494, 1, 0, 0, 0, 2227, 2228, 7, 29, 0, 0, 2228, 
			2229, 7, 5, 0, 0, 2229, 2230, 7, 5, 0, 0, 2230, 2231, 7, 25, 0, 0, 2231, 
			496, 1, 0, 0, 0, 2232, 2233, 7, 29, 0, 0, 2233, 2234, 7, 30, 0, 0, 2234, 
			2235, 7, 5, 0, 0, 2235, 2236, 7, 21, 0, 0, 2236, 498, 1, 0, 0, 0, 2237, 
			2238, 7, 29, 0, 0, 2238, 2239, 7, 30, 0, 0, 2239, 2240, 7, 5, 0, 0, 2240, 
			2241, 7, 18, 0, 0, 2241, 2242, 7, 5, 0, 0, 2242, 500, 1, 0, 0, 0, 2243, 
			2244, 7, 29, 0, 0, 2244, 2245, 7, 11, 0, 0, 2245, 2246, 7, 23, 0, 0, 
			2246, 2247, 7, 30, 0, 0, 2247, 502, 1, 0, 0, 0, 2248, 2249, 7, 29, 0, 
			0, 2249, 2250, 7, 11, 0, 0, 2250, 2251, 7, 23, 0, 0, 2251, 2252, 7, 30, 
			0, 0, 2252, 2253, 7, 11, 0, 0, 2253, 2254, 7, 21, 0, 0, 2254, 504, 1, 
			0, 0, 0, 2255, 2256, 7, 29, 0, 0, 2256, 2257, 7, 11, 0, 0, 2257, 2258, 
			7, 23, 0, 0, 2258, 2259, 7, 30, 0, 0, 2259, 2260, 7, 20, 0, 0, 2260, 
			2261, 7, 24, 0, 0, 2261, 2262, 7, 23, 0, 0, 2262, 506, 1, 0, 0, 0, 2263, 
			2264, 7, 29, 0, 0, 2264, 2265, 7, 18, 0, 0, 2265, 2266, 7, 22, 0, 0, 
			2266, 2267, 7, 32, 0, 0, 2267, 2268, 7, 32, 0, 0, 2268, 2269, 7, 5, 0, 
			0, 2269, 2270, 7, 18, 0, 0, 2270, 508, 1, 0, 0, 0, 2271, 2272, 7, 12, 
			0, 0, 2272, 2273, 7, 31, 0, 0, 2273, 2274, 7, 7, 0, 0, 2274, 510, 1, 
			0, 0, 0, 2275, 2276, 7, 12, 0, 0, 2276, 2277, 7, 31, 0, 0, 2277, 2278, 
			7, 7, 0, 0, 2278, 2279, 7, 22, 0, 0, 2279, 2280, 7, 28, 0, 0, 2280, 2281, 
			7, 28, 0, 0, 2281, 512, 1, 0, 0, 0, 2282, 2283, 7, 12, 0, 0, 2283, 2284, 
			7, 31, 0, 0, 2284, 2285, 7, 7, 0, 0, 2285, 2286, 7, 22, 0, 0, 2286, 2287, 
			7, 23, 0, 0, 2287, 2288, 7, 23, 0, 0, 2288, 2289, 7, 18, 0, 0, 2289, 
			2290, 7, 11, 0, 0, 2290, 2291, 7, 10, 0, 0, 2291, 2292, 7, 24, 0, 0, 
			2292, 2293, 7, 23, 0, 0, 2293, 2294, 7, 5, 0, 0, 2294, 2295, 7, 19, 0, 
			0, 2295, 514, 1, 0, 0, 0, 2296, 2297, 7, 12, 0, 0, 2297, 2298, 7, 31, 
			0, 0, 2298, 2299, 7, 7, 0, 0, 2299, 2300, 7, 5, 0, 0, 2300, 2301, 7, 
			7, 0, 0, 2301, 2302, 7, 5, 0, 0, 2302, 2303, 7, 31, 0, 0, 2303, 2304, 
			7, 5, 0, 0, 2304, 2305, 7, 21, 0, 0, 2305, 2306, 7, 23, 0, 0, 2306, 516, 
			1, 0, 0, 0, 2307, 2308, 7, 12, 0, 0, 2308, 2309, 7, 31, 0, 0, 2309, 2310, 
			7, 7, 0, 0, 2310, 2311, 7, 5, 0, 0, 2311, 2312, 7, 12, 0, 0, 2312, 2313, 
			7, 11, 0, 0, 2313, 2314, 7, 19, 0, 0, 2314, 2315, 7, 23, 0, 0, 2315, 
			2316, 7, 19, 0, 0, 2316, 518, 1, 0, 0, 0, 2317, 2318, 7, 12, 0, 0, 2318, 
			2319, 7, 31, 0, 0, 2319, 2320, 7, 7, 0, 0, 2320, 2321, 7, 8, 0, 0, 2321, 
			2322, 7, 20, 0, 0, 2322, 2323, 7, 18, 0, 0, 2323, 2324, 7, 5, 0, 0, 2324, 
			2325, 7, 19, 0, 0, 2325, 2326, 7, 23, 0, 0, 2326, 520, 1, 0, 0, 0, 2327, 
			2328, 7, 12, 0, 0, 2328, 2329, 7, 31, 0, 0, 2329, 2330, 7, 7, 0, 0, 2330, 
			2331, 7, 32, 0, 0, 2331, 2332, 7, 11, 0, 0, 2332, 522, 1, 0, 0, 0, 2333, 
			2334, 7, 12, 0, 0, 2334, 2335, 7, 31, 0, 0, 2335, 2336, 7, 7, 0, 0, 2336, 
			2337, 7, 33, 0, 0, 2337, 2338, 7, 24, 0, 0, 2338, 2339, 7, 5, 0, 0, 2339, 
			2340, 7, 18, 0, 0, 2340, 2341, 7, 26, 0, 0, 2341, 524, 1, 0, 0, 0, 2342, 
			2343, 7, 12, 0, 0, 2343, 2344, 7, 31, 0, 0, 2344, 2345, 7, 7, 0, 0, 2345, 
			2346, 7, 23, 0, 0, 2346, 2347, 7, 22, 0, 0, 2347, 2348, 7, 10, 0, 0, 
			2348, 2349, 7, 7, 0, 0, 2349, 2350, 7, 5, 0, 0, 2350, 526, 1, 0, 0, 0, 
			2351, 2352, 7, 26, 0, 0, 2352, 2353, 7, 5, 0, 0, 2353, 2354, 7, 22, 0, 
			0, 2354, 2355, 7, 18, 0, 0, 2355, 528, 1, 0, 0, 0, 2356, 2357, 7, 34, 
			0, 0, 2357, 2358, 7, 20, 0, 0, 2358, 2359, 7, 21, 0, 0, 2359, 2360, 7, 
			5, 0, 0, 2360, 2361, 7, 9, 0, 0, 2361, 530, 1, 0, 0, 0, 2362, 2363, 7, 
			23, 0, 0, 2363, 2364, 7, 18, 0, 0, 2364, 2365, 7, 24, 0, 0, 2365, 2366, 
			7, 5, 0, 0, 2366, 532, 1, 0, 0, 0, 2367, 2368, 7, 8, 0, 0, 2368, 2369, 
			7, 22, 0, 0, 2369, 2370, 7, 7, 0, 0, 2370, 2371, 7, 19, 0, 0, 2371, 2372, 
			7, 5, 0, 0, 2372, 534, 1, 0, 0, 0, 2373, 2374, 7, 21, 0, 0, 2374, 2375, 
			7, 24, 0, 0, 2375, 2376, 7, 7, 0, 0, 2376, 2377, 7, 7, 0, 0, 2377, 536, 
			1, 0, 0, 0, 2378, 2379, 7, 35, 0, 0, 2379, 538, 1, 0, 0, 0, 2380, 2385, 
			3, 537, 268, 0, 2381, 2384, 3, 537, 268, 0, 2382, 2384, 3, 7, 3, 0, 2383, 
			2381, 1, 0, 0, 0, 2383, 2382, 1, 0, 0, 0, 2384, 2387, 1, 0, 0, 0, 2385, 
			2383, 1, 0, 0, 0, 2385, 2386, 1, 0, 0, 0, 2386, 540, 1, 0, 0, 0, 2387, 
			2385, 1, 0, 0, 0, 2388, 2389, 5, 96, 0, 0, 2389, 542, 1, 0, 0, 0, 2390, 
			2397, 3, 541, 270, 0, 2391, 2396, 3, 51, 25, 0, 2392, 2393, 5, 92, 0, 
			0, 2393, 2396, 3, 541, 270, 0, 2394, 2396, 8, 36, 0, 0, 2395, 2391, 1, 
			0, 0, 0, 2395, 2392, 1, 0, 0, 0, 2395, 2394, 1, 0, 0, 0, 2396, 2399, 
			1, 0, 0, 0, 2397, 2395, 1, 0, 0, 0, 2397, 2398, 1, 0, 0, 0, 2398, 2400, 
			1, 0, 0, 0, 2399, 2397, 1, 0, 0, 0, 2400, 2401, 3, 541, 270, 0, 2401, 
			544, 1, 0, 0, 0, 38, 0, 548, 560, 562, 576, 581, 598, 603, 609, 613, 
			619, 622, 627, 634, 636, 643, 651, 661, 674, 677, 688, 690, 698, 700, 
			709, 711, 720, 722, 727, 740, 755, 767, 772, 792, 2383, 2385, 2395, 2397, 
			1, 6, 0, 0
		];
	}