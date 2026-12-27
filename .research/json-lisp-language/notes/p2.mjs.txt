import { createRequire } from 'node:module'
const require = createRequire(import.meta.url)
const Ajv = require('ajv').default ?? require('ajv')
const { jsonc } = require('jsonc')
const schema = jsonc.parse(require('node:fs').readFileSync('schema/draft-07/schema.jsonc','utf8'))
const v = new Ajv({ allowUnionTypes: true, strictTuples: false }).compile(schema)
for (const c of [['str','a'],['str','a','b'],['not',true],['list',1],['list',1,2],['ret','x'],['x'],['partial',['+',1]],['+',1],['+',1,2]])
  console.log(v(c)?'valid  ':'invalid', JSON.stringify(c), v.errors?.at(-1)?.message ?? '', JSON.stringify(v.errors?.at(-1)?.params ?? ''))
