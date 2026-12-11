// vscode-tmgrammar-test calls `require("glob").sync(pattern)`, which glob 14 no longer offers as a default
// export. This keeps that one call and lets glob 14 (the patched one) do the work.
const { globSync } = require('glob-modern');
module.exports = { sync: (pattern) => globSync(pattern) };
