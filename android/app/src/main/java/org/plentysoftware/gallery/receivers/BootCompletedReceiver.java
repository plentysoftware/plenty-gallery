package org.plentysoftware.gallery.receivers;

/**
 * 0.20.4's restart receiver, kept by name: after a restart (or an update), Gallery's Rust looks again for new photos,
 * empties the bin of what's over 30 days and plans the next sync (plenty-shell's PlentyAlarm hands it the event).
 */
public class BootCompletedReceiver extends org.plentysoftware.shell.PlentyAlarm {}
