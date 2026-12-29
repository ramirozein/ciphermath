import { defineConfig } from 'vite-plus';
export default defineConfig({
    fmt:{printWidth:120,tabWidth:4,singleQuote:true,ignorePatterns:['src/js/wasm/generated/**','src/generated/**']},
    lint:{ignorePatterns:['src/js/wasm/generated/**','src/generated/**']},
});
