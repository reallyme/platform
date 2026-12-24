# SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
# SPDX-License-Identifier: MIT OR Apache-2.0

"""Parse only the Rust type syntax used by native consumers."""

import re

_TOKEN = re.compile(r"::|->|'[a-z_][a-z_0-9]*|[a-zA-Z][a-zA-Z_0-9]*|[<>()&,=+\[\]]")


def require(condition):
    if not condition:
        raise ValueError("invalid native binding")


def identifier(name):
    require(re.fullmatch(r"_?[a-zA-Z][a-zA-Z0-9_]*", name))
    return name


def parameter(value):
    if value.startswith("'"):
        require(re.fullmatch(r"'[a-z_][a-z_0-9]*", value))
        return value
    require(re.fullmatch(r"[A-Z][a-zA-Z0-9]*", value))
    return value


_MAX_TYPE_LENGTH = 1024
_MAX_TYPE_DEPTH = 24


class _TypeParser:
    def __init__(self, text):
        require(0 < len(text) <= _MAX_TYPE_LENGTH)
        self._tokens = []
        position = 0
        while position < len(text):
            if text[position] == " ":
                position += 1
                continue
            token = _TOKEN.match(text, position)
            require(token)
            self._tokens.append(token.group())
            position = token.end()
        self._position = 0

    def _peek(self):
        return self._tokens[self._position] if self._position < len(self._tokens) else ""

    def _take(self, token):
        if self._peek() != token:
            return False
        self._position += 1
        return True

    def _word(self):
        name = identifier(self._peek())
        self._position += 1
        return name

    def _lifetime(self):
        value = self._peek()
        require(value.startswith("'"))
        self._position += 1
        return value

    def _sequence(self, end, depth, *, generic=False):
        if not generic and self._take(end):
            return
        while True:
            if generic and self._peek().startswith("'"):
                self._lifetime()
            else:
                if generic and self._tokens[self._position + 1:self._position + 2] == ["="]:
                    parameter(self._word())
                    self._position += 1
                self._rust_type(depth + 1)
            if self._take(end):
                return
            require(self._take(","))
            if self._take(end):
                return

    def _trait(self, depth):
        require(depth < _MAX_TYPE_DEPTH)
        if self._take("for"):
            require(self._take("<"))
            self._lifetime()
            require(self._take(">"))
        name = self._word()
        while self._take("::"):
            name = self._word()
        require(name in {"bool", "usize", "i64", "str", "u8"} or name[0].isupper())
        if self._take("<"):
            self._sequence(">", depth, generic=True)
        elif name in {"Fn", "FnMut", "FnOnce"}:
            require(self._take("("))
            self._sequence(")", depth)
            if self._take("->"):
                self._rust_type(depth + 1)

    def _rust_type(self, depth=0):
        require(depth < _MAX_TYPE_DEPTH)
        if self._take("&"):
            if self._peek().startswith("'"):
                self._lifetime()
            self._take("mut")
            self._rust_type(depth + 1)
        elif self._take("("):
            self._sequence(")", depth)
        elif self._take("["):
            self._rust_type(depth + 1)
            require(self._take("]"))
        elif self._take("dyn") or self._take("impl"):
            self._trait(depth)
            while self._take("+"):
                if self._peek().startswith("'"):
                    self._lifetime()
                else:
                    self._trait(depth)
        else:
            self._trait(depth)

    def _validate(self, *, constraint):
        if not constraint:
            self._rust_type()
        elif self._peek().startswith("'"):
            self._lifetime()
        else:
            self._trait(0)
        require(not self._peek())


def rust_type(value):
    _TypeParser(value)._validate(constraint=False)
    return value


def bound(spec):
    path = spec["parameter"].split("::")
    require(all(parameter(part) and not part.startswith("'") for part in path))
    constraints = spec["constraints"]
    require(constraints and len(set(constraints)) == len(constraints))
    for constraint in constraints:
        _TypeParser(constraint)._validate(constraint=True)
    return spec["parameter"] + ": " + " + ".join(constraints)
