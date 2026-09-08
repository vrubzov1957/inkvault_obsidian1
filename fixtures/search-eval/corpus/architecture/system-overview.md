# System Architecture Overview

InkVault uses one SQLite FTS5 full-text index and a separate Nucleo navigation matcher. The application layer coordinates search without executing SQL. Search results resolve current source before navigation.
