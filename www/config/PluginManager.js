Ext.define('PBS.config.InstalledPluginView', {
    extend: 'Ext.grid.Panel',
    xtype: 'pbsInstalledPluginView',
    title: gettext('Installed Plugins'),
    store: { fields: ['id', 'name', 'version', 'state', 'manifest', 'configuration', 'publisher', 'can_rollback', 'receipts'] },
    controller: {
        xclass: 'Ext.app.ViewController',
        reload: function () {
            let view = this.getView();
            if (view.destroyed) { return; }
            Proxmox.Utils.API2Request({
                url: '/config/plugin-packages', method: 'GET',
                success: function (response) {
                    if (view.destroyed) { return; }
                    view.digest = response.result.digest;
                    view.getStore().loadData(response.result.data);
                },
                failure: function (response) {
                    if (!view.destroyed) { Ext.Msg.alert(gettext('Error'), response.htmlStatus); }
                },
            });
        },
        selected: function () { return this.getView().getSelection()[0]; },
        request: function (method, params, success, suffix) {
            let controller = this;
            let view = controller.getView();
            if (!view.digest || view.destroyed) { return; }
            params.digest = params.digest || view.digest;
            Proxmox.Utils.API2Request({
                url: '/config/plugin-packages' + (suffix || ''), method: method, params: params,
                success: function (response) {
                    if (view.destroyed) { return; }
                    controller.reload();
                    if (success) { success(response); }
                },
                failure: function (response) {
                    if (!view.destroyed) { Ext.Msg.alert(gettext('Error'), response.htmlStatus); }
                },
            });
        },
        install: function () {
            let controller = this;
            let view = controller.getView();
            if (!view.digest) { controller.reload(); return; }
            let digest = view.digest;
            let win = Ext.create('Ext.window.Window', {
                title: gettext('Install or Update Plugin'), modal: true, width: 680, layout: 'fit',
                items: [{ xtype: 'form', bodyPadding: 12,
                    defaults: { anchor: '100%', labelWidth: 170 },
                    items: [
                        { xtype: 'displayfield', value: gettext('Select a signed .pbsplugin.json file. Verify the publisher fingerprint against its release documentation before approving installation.') },
                        { xtype: 'filefield', fieldLabel: gettext('Plugin Package'), buttonText: gettext('Browse'),
                            listeners: { change: function (field) {
                                let file = field.fileInputEl.dom.files[0];
                                if (!file) { return; }
                                if (file.size > 65536) { Ext.Msg.alert(gettext('Error'), gettext('Package exceeds 64 KiB.')); return; }
                                file.text().then(function (content) {
                                    if (win.destroyed) { return; }
                                    win.down('[name=package]').setValue(content);
                                    try {
                                        let envelope = JSON.parse(content);
                                        let manifest = JSON.parse(envelope.payload);
                                        win.down('[name=summary]').setValue(Ext.String.htmlEncode(manifest.name + ' ' + manifest.version + ' — ' + manifest.description));
                                    } catch (error) { Ext.Msg.alert(gettext('Error'), gettext('Invalid plugin package JSON.')); }
                                }).catch(function () { Ext.Msg.alert(gettext('Error'), gettext('Could not read package.')); });
                            } } },
                        { xtype: 'displayfield', name: 'summary', fieldLabel: gettext('Plugin') },
                        { xtype: 'textareafield', name: 'package', fieldLabel: gettext('Signed Package'), height: 140, allowBlank: false },
                        { xtype: 'textfield', name: 'publisher', fieldLabel: gettext('Publisher SHA-256'), allowBlank: false, regex: /^[a-f0-9]{64}$/ },
                        { xtype: 'checkbox', name: 'approve', fieldLabel: gettext('Approve Capability'), boxLabel: gettext('ui.message: show a configured text message in PBS') },
                        { xtype: 'checkbox', name: 'reset', fieldLabel: gettext('Saved Configuration'), boxLabel: gettext('Discard retained settings from a previous uninstall and use package defaults') },
                        { xtype: 'displayfield', value: gettext('New plugins start disabled. Disable an existing plugin before updating it. A publisher key change requires explicit removal and new approval.') },
                    ] }],
                buttons: [{ text: gettext('Install'), handler: function (button) {
                    let form = win.down('form').getForm();
                    if (!form.isValid()) { return; }
                    let values = form.getFieldValues();
                    if (!values.approve) { Ext.Msg.alert(gettext('Error'), gettext('Explicit capability approval is required.')); return; }
                    button.setDisabled(true);
                    Proxmox.Utils.API2Request({
                        url: '/config/plugin-packages', method: 'POST',
                        params: { package: values.package, publisher: values.publisher, grants: JSON.stringify(['ui.message']), digest: digest, reset_configuration: Boolean(values.reset) },
                        success: function () { win.close(); controller.reload(); },
                        failure: function (response) { if (!win.destroyed) { button.setDisabled(false); Ext.Msg.alert(gettext('Error'), response.htmlStatus); } },
                    });
                } }],
            });
            win.show();
        },
        configure: function () {
            let controller = this;
            let record = controller.selected();
            if (!record) { return; }
            if (record.get('state') === 'enabled') { Ext.Msg.alert(gettext('Error'), gettext('Disable this plugin before configuring it.')); return; }
            let digest = controller.getView().digest;
            let values = record.get('configuration');
            let items = record.get('manifest').configuration.map(function (field) {
                let result = { name: field.id, fieldLabel: Ext.String.htmlEncode(field.label), value: values[field.id], anchor: '100%' };
                if (field.kind === 'boolean') { result.xtype = 'checkbox'; result.checked = values[field.id]; }
                else if (field.kind === 'integer') { Object.assign(result, { xtype: 'numberfield', allowBlank: false, allowDecimals: false, minValue: -1000000, maxValue: 1000000 }); }
                else if (field.kind === 'enum') { Object.assign(result, { xtype: 'combo', store: field.choices.map(function (v) { return [v, v]; }), displayField: 'field2', valueField: 'field1', listConfig: { getInnerTpl: function () { return '{field2:htmlEncode}'; } }, editable: false, forceSelection: true, allowBlank: false, queryMode: 'local' }); }
                else { Object.assign(result, { xtype: 'textfield', maxLength: 256 }); }
                return result;
            });
            let win = Ext.create('Ext.window.Window', {
                title: gettext('Configure Plugin'), modal: true, width: 520, layout: 'fit',
                items: [{ xtype: 'form', bodyPadding: 12, items: items }],
                buttons: [{ text: gettext('Save'), handler: function () {
                    let form = win.down('form').getForm();
                    if (form.isValid()) {
                        let configuration = Object.create(null);
                        record.get('manifest').configuration.forEach(function (field) { configuration[field.id] = form.findField(field.id).getValue(); });
                        controller.request('PUT', { id: record.get('id'), operation: 'configure', digest: digest, configuration: JSON.stringify(configuration) }, function () { win.close(); });
                    }
                } }],
            });
            win.show();
        },
        toggle: function () {
            let record = this.selected();
            if (record) { this.request('PUT', { id: record.get('id'), operation: record.get('state') === 'enabled' ? 'disable' : 'enable' }); }
        },
        rollback: function () {
            let controller = this;
            let record = controller.selected();
            if (!record) { return; }
            let digest = controller.getView().digest;
            Ext.Msg.confirm(gettext('Rollback Plugin'), gettext('Restore the previous signed version? The plugin must be disabled.'), function (answer) {
                if (answer === 'yes') { controller.request('PUT', { id: record.get('id'), operation: 'rollback', digest: digest }); }
            });
        },
        remove: function () {
            let controller = this;
            let record = controller.selected();
            if (!record) { return; }
            let digest = controller.getView().digest;
            let win = Ext.create('Ext.window.Window', {
                title: gettext('Remove Plugin'), modal: true, width: 470, layout: 'fit',
                items: [{ xtype: 'form', bodyPadding: 12, items: [
                    { xtype: 'displayfield', value: gettext('Remove this disabled plugin?') },
                    { xtype: 'checkbox', name: 'keep', boxLabel: gettext('Retain configuration for reinstallation'), checked: true },
                ] }],
                buttons: [{ text: gettext('Remove'), handler: function () {
                    controller.request('DELETE', { id: record.get('id'), digest: digest,
                        forget_configuration: !win.down('[name=keep]').getValue() }, function () { win.close(); });
                } }],
            });
            win.show();
        },
        run: function () {
            let controller = this;
            let record = controller.selected();
            if (!record) { return; }
            let digest = controller.getView().digest;
            let actions = record.get('manifest').actions;
            let win = Ext.create('Ext.window.Window', {
                title: gettext('Run Plugin Action'), modal: true, width: 500, layout: 'fit',
                items: [{ xtype: 'form', bodyPadding: 12, items: [{ xtype: 'combo', name: 'action', fieldLabel: gettext('Action'),
                    store: actions.map(function (action) { return [action.id, action.label]; }), value: actions[0].id,
                    displayField: 'field2', valueField: 'field1', listConfig: { getInnerTpl: function () { return '{field2:htmlEncode}'; } }, editable: false, forceSelection: true, queryMode: 'local', anchor: '100%' }] }],
                buttons: [{ text: gettext('Run'), handler: function () {
                    let operationId = Array.from(crypto.getRandomValues(new Uint8Array(16)), function (b) { return b.toString(16).padStart(2, '0'); }).join('');
                    controller.request('POST', { id: record.get('id'), action: win.down('form').getForm().getValues().action, digest: digest, operation_id: operationId }, function (response) {
                        win.close();
                        Ext.Msg.alert(gettext('Plugin Result'), Ext.String.htmlEncode(response.result.data.message));
                    }, '/run');
                } }],
            });
            win.show();
        },
        history: function () {
            let record = this.selected();
            if (!record) { return; }
            let receipts = record.get('receipts') || [];
            let text = receipts.map(function (r) { return new Date(r.timestamp * 1000).toISOString() + ' — ' + r.actor + ': ' + r.message; }).join('\n');
            Ext.create('Ext.window.Window', { title: gettext('Recent Plugin Actions'), modal: true, width: 700, height: 360, layout: 'fit',
                items: [{ xtype: 'textareafield', readOnly: true, value: text || gettext('No actions have run yet.') }] }).show();
        },
    },
    listeners: { activate: 'reload' },
    tbar: [
        { text: gettext('Install / Update'), handler: 'install' },
        { xtype: 'proxmoxButton', text: gettext('Configure'), handler: 'configure', disabled: true },
        { xtype: 'proxmoxButton', text: gettext('Enable / Disable'), handler: 'toggle', disabled: true },
        { xtype: 'proxmoxButton', text: gettext('Run Action'), handler: 'run', disabled: true },
        { xtype: 'proxmoxButton', text: gettext('History'), handler: 'history', disabled: true },
        { xtype: 'proxmoxButton', text: gettext('Rollback'), handler: 'rollback', disabled: true },
        { xtype: 'proxmoxButton', text: gettext('Remove'), handler: 'remove', disabled: true },
        { text: gettext('Refresh'), handler: 'reload' },
    ],
    columns: [
        { text: gettext('Plugin'), dataIndex: 'name', flex: 1, renderer: Ext.String.htmlEncode },
        { text: gettext('Version'), dataIndex: 'version', width: 100, renderer: Ext.String.htmlEncode },
        { text: gettext('State'), dataIndex: 'state', width: 110, renderer: Ext.String.htmlEncode },
        { text: gettext('Publisher SHA-256'), dataIndex: 'publisher', flex: 2, renderer: Ext.String.htmlEncode },
    ],
});

Ext.define('PBS.config.PluginManager', {
    extend: 'Ext.tab.Panel', xtype: 'pbsPluginView', title: gettext('Plugins'),
    items: [{ xtype: 'pbsInstalledPluginView' }, { xtype: 'pbsLegacyPluginView', title: gettext('Legacy Agent Descriptors') }],
});
