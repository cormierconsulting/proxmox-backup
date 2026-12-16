const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const test = require('node:test');
const vm = require('node:vm');

function setup() {
    const classes = new Map();
    let created;
    let request;
    let formValues;
    const encode = text => String(text).replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;');
    vm.runInNewContext(fs.readFileSync(path.join(__dirname, '../www/config/PluginManager.js'), 'utf8'), {
        Ext: { define: (name, config) => classes.set(name, config), String: { htmlEncode: encode },
            create: (_name, config) => { created = config; return { show() {}, down: () => ({ getForm: () => ({ isValid: () => true, getFieldValues: () => formValues }) }) }; }, Msg: { alert() {} } },
        Proxmox: { Utils: { API2Request: options => { request = options; } } },
        gettext: text => text,
    });
    return { controller: classes.get('PBS.config.InstalledPluginView').controller,
        created: () => created, request: () => request, formValues: values => { formValues = values; } };
}

test('plugin-provided labels and enum options are rendered as text', () => {
    const ui = setup();
    const record = { get: name => ({ state: 'disabled', configuration: { name: 'World' },
        manifest: { configuration: [{ id: 'name', kind: 'enum', label: '<img onerror=alert(1)>', choices: ['<script>'] }] } })[name] };
    ui.controller.configure.call({ selected: () => record, getView: () => ({ digest: 'original' }) });
    const field = ui.created().items[0].items[0];
    assert.equal(field.fieldLabel, '&lt;img onerror=alert(1)&gt;');
    assert.equal(field.listConfig.getInnerTpl(), '{field2:htmlEncode}');
});

test('request preserves a dialog snapshot digest instead of overwriting it after refresh', () => {
    const ui = setup();
    const controller = { getView: () => ({ digest: 'newer', destroyed: false }) };
    ui.controller.request.call(controller, 'PUT', { id: 'com.example.plugin', digest: 'original' });
    assert.equal(ui.request().params.digest, 'original');
});

test('install resets retained settings only after explicit opt-in', () => {
    for (const reset of [false, true]) {
        const ui = setup();
        ui.controller.install.call({ getView: () => ({ digest: 'original' }) });
        ui.formValues({ package: '{}', publisher: 'a'.repeat(64), approve: true, reset });
        ui.created().buttons[0].handler({ setDisabled() {} });
        assert.equal(ui.request().params.reset_configuration, reset);
    }
});
