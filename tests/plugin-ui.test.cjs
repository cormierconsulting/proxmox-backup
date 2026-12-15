const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const test = require('node:test');
const vm = require('node:vm');

function setup() {
    let definition;
    let request;
    let loaded;
    const alerts = [];
    vm.runInNewContext(fs.readFileSync(path.join(__dirname, '../www/config/PluginView.js'), 'utf8'), {
        Ext: {
            define: (_name, config) => { definition = config; },
            String: { htmlEncode: value => value },
            Msg: { alert: (...args) => alerts.push(args) },
        },
        gettext: value => value,
        Proxmox: { Utils: { API2Request: options => { request = options; } } },
    });
    const view = {
        destroyed: false,
        getStore() {
            assert.equal(this.destroyed, false, 'callback touched a destroyed view');
            return { loadData: data => { loaded = data; } };
        },
    };
    const controller = { getView: () => view };
    return { view, alerts, reload: () => definition.controller.reload.call(controller),
        request: () => request, loaded: () => loaded };
}

test('live reload publishes the response data and matching digest', () => {
    const ui = setup();
    ui.reload();
    const data = [{ id: 'com.example.agent' }];
    ui.request().success({ result: { data, digest: 'current' } });
    assert.equal(ui.loaded(), data);
    assert.equal(ui.view.digest, 'current');
});

test('navigating away ignores delayed success and failure callbacks', () => {
    const ui = setup();
    ui.reload();
    ui.view.destroyed = true;
    ui.request().success({ result: { data: [], digest: 'stale' } });
    ui.request().failure({ htmlStatus: 'late network error' });
    assert.equal(ui.loaded(), undefined);
    assert.equal(ui.view.digest, undefined);
    assert.equal(ui.alerts.length, 0);
});

test('destroyed view does not issue another reload request', () => {
    const ui = setup();
    ui.view.destroyed = true;
    ui.reload();
    assert.equal(ui.request(), undefined);
});
