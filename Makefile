UNIT_DIR := $(HOME)/.config/systemd/user

.PHONY: install uninstall

install:
	cargo install --path . --root $(HOME)/.local --locked
	install -Dm644 dist/yume-log.service $(UNIT_DIR)/yume-log.service
	systemctl --user daemon-reload
	systemctl --user enable yume-log
	systemctl --user restart yume-log
	@echo "yume-log is on http://127.0.0.1:4747"

uninstall:
	systemctl --user disable --now yume-log
	rm -f $(UNIT_DIR)/yume-log.service $(HOME)/.local/bin/yume-log
	systemctl --user daemon-reload
