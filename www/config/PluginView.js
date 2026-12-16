Ext.define('PBS.config.LegacyPluginView', {
    extend: 'Ext.grid.Panel',
    xtype: 'pbsLegacyPluginView',
    title: gettext('Plugins'),
    store: { fields: ['id', 'name', 'version', 'state', 'endpoint', 'certificate_sha256', 'manifest'] },
    controller: {
        xclass: 'Ext.app.ViewController',
        reload: function () {
            let view = this.getView();
            if (view.destroyed) { return; }
            Proxmox.Utils.API2Request({
                url: '/config/plugins',
                method: 'GET',
                success: function (response) {
                    if (view.destroyed) { return; }
                    view.digest = response.result.digest;
                    view.getStore().loadData(response.result.data);
                },
                failure: function (response) {
                    if (view.destroyed) { return; }
                    Ext.Msg.alert(gettext('Error'), response.htmlStatus);
                },
            });
        },
        install: function () { this.editRegistration(false); },
        configure: function () { this.editRegistration(true); },
        editRegistration: function (replace) {
            let controller = this;
            let view = controller.getView();
            let record = view.getSelection()[0];
            if (replace && !record) { return; }
            if (!view.digest) { controller.reload(); return; }
            let digest = view.digest;
            let win = Ext.create('Ext.window.Window', {
                title: replace ? gettext('Configure Plugin') : gettext('Install Integration Descriptor'),
                modal: true,
                width: 650,
                layout: 'fit',
                items: [{
                    xtype: 'form',
                    bodyPadding: 12,
                    defaults: { anchor: '100%', labelWidth: 150 },
                    items: [
                        { xtype: 'displayfield', value: gettext('Experimental: registers a descriptor only. Agent installation and activation are pending.') },
                        { xtype: 'textareafield', name: 'manifest', fieldLabel: gettext('Manifest JSON'), height: 220, allowBlank: false,
                            readOnly: replace, value: replace ? JSON.stringify(record.get('manifest'), null, 2) : '' },
                        { xtype: 'textfield', name: 'endpoint', fieldLabel: gettext('Agent HTTPS Origin'), allowBlank: false,
                            value: replace ? record.get('endpoint') : '' },
                        { xtype: 'textfield', name: 'certificate_sha256', fieldLabel: gettext('Certificate SHA-256'), allowBlank: false,
                            regex: /^[a-fA-F0-9]{64}$/, value: replace ? record.get('certificate_sha256') : '' },
                    ],
                }],
                buttons: [{
                    text: gettext('Save'),
                    handler: function (button) {
                        let form = win.down('form').getForm();
                        if (!form.isValid()) { return; }
                        let values = form.getValues();
                        let manifest;
                        try { manifest = JSON.parse(values.manifest); } catch (error) {
                            Ext.Msg.alert(gettext('Error'), gettext('Manifest must be valid JSON.'));
                            return;
                        }
                        button.setDisabled(true);
                        Proxmox.Utils.API2Request({
                            url: '/config/plugins', method: 'POST',
                            params: { registration: JSON.stringify({ manifest: manifest, endpoint: values.endpoint,
                                certificate_sha256: values.certificate_sha256 }), digest: digest, replace: replace },
                            success: function () { win.close(); controller.reload(); },
                            failure: function (response) {
                                button.setDisabled(false);
                                Ext.Msg.alert(gettext('Error'), response.htmlStatus);
                            },
                        });
                    },
                }],
            });
            win.show();
        },
        remove: function () {
            let controller = this;
            let view = controller.getView();
            let record = view.getSelection()[0];
            if (!record || !view.digest) { return; }
            let digest = view.digest;
            Ext.Msg.confirm(gettext('Remove Plugin'), gettext('Remove this integration descriptor? Remote backups and agent software are retained.'), function (answer) {
                if (answer !== 'yes') { return; }
                Proxmox.Utils.API2Request({
                    url: '/config/plugins', method: 'DELETE', params: { id: record.get('id'), digest: digest },
                    success: function () { controller.reload(); },
                    failure: function (response) { Ext.Msg.alert(gettext('Error'), response.htmlStatus); },
                });
            });
        },
    },
    listeners: { activate: 'reload' },
    tbar: [
        { text: gettext('Install Descriptor'), handler: 'install' },
        { xtype: 'proxmoxButton', text: gettext('Configure'), handler: 'configure', disabled: true },
        { xtype: 'proxmoxButton', text: gettext('Remove'), handler: 'remove', disabled: true },
        { text: gettext('Refresh'), handler: 'reload' },
    ],
    columns: [
        { text: gettext('Plugin'), dataIndex: 'name', flex: 1, renderer: Ext.String.htmlEncode },
        { text: gettext('Version'), dataIndex: 'version', width: 100, renderer: Ext.String.htmlEncode },
        { text: gettext('State'), dataIndex: 'state', width: 120, renderer: Ext.String.htmlEncode },
        { text: gettext('Agent'), dataIndex: 'endpoint', flex: 1, renderer: Ext.String.htmlEncode },
    ],
});
