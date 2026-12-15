const assert = require('node:assert/strict');
const test = require('node:test');
const schema = require('../docs/plugins/manifest.schema.json');

test('manifest patterns reject trailing line terminators in JavaScript validators', () => {
    for (const [field, value] of [['name', 'Agent'], ['id', 'com.example.agent'], ['version', '1.0.0']]) {
        const pattern = new RegExp(schema.properties[field].pattern);
        assert.equal(pattern.test(value), true);
        const terminators = field === 'name' ? ['\n', '\r'] : ['\n', '\r', '\u2028', '\u2029'];
        for (const terminator of terminators) {
            assert.equal(pattern.test(value + terminator), false, `${field} accepted a trailing terminator`);
        }
    }
});
