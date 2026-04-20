/**
 * Plan 03-04 — Monaco MQL4 Monarch grammar registration.
 *
 * Registers the `mql4` language with Monaco once (idempotent guard
 * matches Plan 02-04's monacoSetup.ts pattern).
 *
 * The tokenizer highlights:
 *   - MQL4 keywords + types
 *   - Built-in functions (iATR, iHighest, OrderSend, etc.)
 *   - `//#phalanx key: value` sentinel lines — comment.phalanx token
 *     so they are visually distinct from regular `//` comments.
 *   - Strings, numbers, operators, comments.
 */

/** Idempotency guard — set after first successful registration. */
let _registered = false;

/** MQL4 language configuration (brackets, comments, auto-close). */
const MQL4_LANG_CONFIG = {
  comments: {
    lineComment: "//",
    blockComment: ["/*", "*/"] as [string, string],
  },
  brackets: [
    ["{", "}"] as [string, string],
    ["[", "]"] as [string, string],
    ["(", ")"] as [string, string],
  ],
  autoClosingPairs: [
    { open: "{", close: "}" },
    { open: "[", close: "]" },
    { open: "(", close: ")" },
    { open: '"', close: '"' },
  ],
};

/** MQL4 Monarch tokenizer. */
const MQL4_MONARCH = {
  defaultToken: "",
  tokenPostfix: ".mql4",

  keywords: [
    "if", "else", "for", "while", "do", "break", "continue", "return",
    "switch", "case", "default", "void", "int", "double", "bool", "string",
    "color", "datetime", "extern", "input", "static", "const", "true",
    "false", "NULL", "#property", "#include", "#define", "#import",
    "class", "struct", "enum",
  ],

  builtins: [
    "iATR", "iHighest", "iLowest", "iMA", "iMACD", "iBands", "iRSI",
    "iStochastic", "iCCI", "iWPR", "iADX", "iEnvelopes", "iFractals",
    "OrderSend", "OrderClose", "OrderModify", "OrderDelete",
    "OrderSelect", "OrdersTotal", "OrderProfit", "OrderLots",
    "OrderMagicNumber", "OrderSymbol", "OrderStopLoss", "OrderTakeProfit",
    "OrderOpenPrice", "OrderOpenTime", "OrderTicket", "OrderType",
    "MarketInfo", "NormalizeDouble", "MathAbs", "MathMax", "MathMin",
    "MathPow", "MathSqrt", "MathFloor", "MathCeil", "MathRound",
    "ArraySize", "ArrayResize", "ArrayCopy", "ArrayInitialize",
    "Print", "Alert", "Comment", "StringConcatenate", "StringLen",
    "SymbolInfoDouble", "SymbolInfoInteger", "AccountBalance",
    "AccountEquity", "AccountFreeMargin", "AccountLeverage",
    "TimeCurrent", "TimeLocal", "Year", "Month", "Day", "Hour", "Minute",
    "Digits", "Point",
  ],

  operators: [
    "=", "+=", "-=", "*=", "/=", "==", "!=", "<", ">", "<=", ">=",
    "&&", "||", "!", "++", "--", "+", "-", "*", "/", "%", "&", "|", "^",
  ],

  symbols: /[=><!~?:&|+\-*/^%]+/,

  tokenizer: {
    root: [
      // Phalanx sentinel comment lines — highlight as comment.phalanx
      [/\/\/#phalanx.*$/, "comment.phalanx"],

      // Regular line comments
      [/\/\/.*$/, "comment"],

      // Block comments
      [/\/\*/, "comment", "@blockComment"],

      // Strings
      [/"([^"\\]|\\.)*$/, "string.invalid"],
      [/"/, "string", "@string"],

      // Numbers
      [/\d+\.\d+([eE][-+]?\d+)?/, "number.float"],
      [/\d+([eE][-+]?\d+)?/, "number"],

      // Preprocessor
      [/#\w+/, "keyword"],

      // Identifiers and keywords
      [
        /[a-zA-Z_]\w*/,
        {
          cases: {
            "@keywords": "keyword",
            "@builtins": "predefined",
            "@default": "identifier",
          },
        },
      ],

      // Whitespace
      [/\s+/, "white"],

      // Operators
      [/@symbols/, "operator"],

      // Delimiters
      [/[{}()\[\]]/, "@brackets"],
      [/[;,.]/, "delimiter"],
    ],

    blockComment: [
      [/[^/*]+/, "comment"],
      [/\/\*/, "comment", "@push"],
      [/\*\//, "comment", "@pop"],
      [/[/*]/, "comment"],
    ],

    string: [
      [/[^\\"]+/, "string"],
      [/\\./, "string.escape"],
      [/"/, "string", "@pop"],
    ],
  },
};

/**
 * Register the MQL4 language with Monaco.
 *
 * Idempotent — safe to call multiple times (subsequent calls are
 * no-ops). Matches the Plan 02-04 `monacoSetup.ts` idempotency pattern.
 */
export function registerMql4Language(): void {
  if (_registered) return;

  // In jsdom tests, monaco may not be available — guard gracefully.
  if (typeof window === "undefined") return;

  import("monaco-editor/esm/vs/editor/editor.api").then((monaco) => {
    // Check if already registered (another call may have resolved first).
    const already = monaco.languages.getLanguages().some((l) => l.id === "mql4");
    if (already) {
      _registered = true;
      return;
    }

    monaco.languages.register({ id: "mql4" });
    monaco.languages.setLanguageConfiguration("mql4", MQL4_LANG_CONFIG);
    monaco.languages.setMonarchTokensProvider("mql4", MQL4_MONARCH as Parameters<typeof monaco.languages.setMonarchTokensProvider>[1]);
    _registered = true;
  }).catch(() => {
    // Monaco import failed (e.g., in test env) — non-fatal.
  });
}

/** Reset the registration flag (test helper only). */
export function _resetMql4Registration(): void {
  _registered = false;
}
