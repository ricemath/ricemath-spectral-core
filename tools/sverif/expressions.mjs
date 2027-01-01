// A closed arithmetic grammar for tolerance coefficients. Never execute input.
export function arithmetic(source) {
  const tokens = source.replace(/(\d)_(?=\d)/g, '$1').match(/\d+(?:\.\d*)?(?:e[+-]?\d+)?|\*\*|[()+*/-]|\S/gi) ?? [];
  let at = 0;
  const atom = () => {
    const token = tokens[at++];
    if (token === '(') {
      const value = sum();
      if (tokens[at++] !== ')') throw new Error('unclosed arithmetic');
      return value;
    }
    if (token === '-') return -atom();
    if (!/^(?:\d+(?:\.\d*)?)(?:e[+-]?\d+)?$/i.test(token ?? '')) throw new Error(`unknown arithmetic: ${source}`);
    const value = Number(token);
    return tokens[at] === '**' ? (at += 1, value ** atom()) : value;
  };
  const product = () => {
    let value = atom();
    while (['*', '/'].includes(tokens[at])) {
      const operator = tokens[at++];
      const right = atom();
      value = operator === '*' ? value * right : value / right;
    }
    return value;
  };
  const sum = () => {
    let value = product();
    while (['+', '-'].includes(tokens[at])) {
      const operator = tokens[at++];
      const right = product();
      value = operator === '+' ? value + right : value - right;
    }
    return value;
  };
  const value = sum();
  if (at !== tokens.length || !Number.isFinite(value) || value < 0) throw new Error(`invalid arithmetic: ${source}`);
  return value;
}

export function argumentsOf(text, start) {
  const args = [];
  let depth = 0;
  let quote = '';
  let begin = start + 1;
  for (let i = begin; i < text.length; i += 1) {
    const c = text[i];
    if (quote) {
      if (c === quote && text[i - 1] !== '\\') quote = '';
    } else if (c === '"' || c === "'") quote = c;
    else if ('([{'.includes(c)) depth += 1;
    else if (')]}'.includes(c)) {
      if (!depth) { args.push(text.slice(begin, i).trim()); return { args, end: i }; }
      depth -= 1;
    } else if (c === ',' && !depth) { args.push(text.slice(begin, i).trim()); begin = i + 1; }
  }
  throw new Error('unclosed call');
}

export function declarations(source) {
  const out = new Map();
  for (const match of source.matchAll(/\b(?:let|const)\s+(?:mut\s+)?(\w+)(?:\s*:\s*[^=;]+)?\s*=\s*([^;]+);/g)) {
    out.set(match[1], match[2].trim());
  }
  return out;
}

export function expand(source, names, seen = new Set()) {
  return source.replace(/\b[A-Za-z_]\w*\b/g, (name) => {
    if (!names.has(name)) return name;
    if (seen.has(name)) throw new Error(`cyclic bound: ${name}`);
    return `(${expand(names.get(name), names, new Set([...seen, name]))})`;
  });
}

// Preserve the scale expression. A scale is not an extra numeric coefficient.
export function coefficient(expression, names = new Map()) {
  // Named scales are terminal symbols. Expanding sample computations would
  // confuse the input values with the coefficient of an error threshold.
  const coefficients = new Map([...names].filter(([name]) => /^(?:tol|limit|tolerance|factor)\d*$|^[A-Z][A-Z_0-9]*$/.test(name)));
  let text = expand(expression, coefficients).replace(/\s+/g, ' ').trim().replace(/f64::from\(f32::EPSILON\)/g, 'T::EPSILON');
  const epsilon = /\b(?:T|f32|f64)::EPSILON(?:\.to_f64\(\))?/;
  const isEpsilon = epsilon.test(text);
  text = text.replace(epsilon, '1');
  // Only these scales occur in spec validation entries. Unknown calls fail.
  for (const pattern of [
    /(?:row|r)\.scale\.parse::<f64>\(\)\.unwrap\(\)/g,
    /f64::from\(u32::try_from\(n\)\.unwrap\(\)\)/g,
    /x\.iter\(\)\.map\(\|v\| v\.to_f64\(\)\.abs\(\)\)\.sum::<f64>\(\)\.max\(1\.0\)/g,
    /(?:want|sum|v|e|expected)\.max\(1\.0\)/g,
    /\(1\.0 \+ (?:v|e|w|expected)\.abs\(\)\)/g,
    /\(1\.0 \+ v\.re \+ v\.im\)/g,
    /\(u\.re \+ u\.im \+ 1\.0\)/g,
    /\(v\.re \+ v\.im \+ 1\.0\)/g,
    /[uw]\.re\.max\([uw]\.im\)\.max\(1e-300\)/g,
    /\bex(?:\.max\(1\.0\))?/g,
    /\bbig\b/g,
    /\bscale\b/g,
  ]) text = text.replace(pattern, '1');
  // Rust numeric type suffixes do not change a coefficient.
  text = text.replace(/(\d)(?:_f64|_f32)\b/g, '$1');
  return { value: arithmetic(text), epsilon: isEpsilon };
}

export function thresholdExpressions(body) {
  const found = [];
  // Numerical comparisons of absolute errors, including all components.
  for (const match of body.matchAll(/\.abs\(\)\s*(?:<=?|>=?)\s*/g)) {
    let depth = 0;
    let end = match.index + match[0].length;
    for (; end < body.length; end += 1) {
      const c = body[end];
      if ('([{'.includes(c)) depth += 1;
      if (')]}'.includes(c)) { if (!depth) break; depth -= 1; }
      if (!depth && (c === ',' || c === ';' || body.slice(end, end + 2) === '&&' || body.slice(end, end + 2) === '||')) break;
    }
    found.push(body.slice(match.index + match[0].length, end).trim());
  }
  return found;
}
