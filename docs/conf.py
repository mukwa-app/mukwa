import tomllib

def read_version() -> str:
    with open("../Cargo.toml","rb") as file:
        manifest = tomllib.load(file)
        return manifest["workspace"]["package"]["version"]

project = 'Mukwa'
copyright = '2026, Wakunguma Kalimukwa'
author = 'Wakunguma Kalimukwa'
release = read_version()

extensions = []

templates_path = ['_templates']
exclude_patterns = ['_build', 'Thumbs.db', '.DS_Store']

html_theme = 'alabaster'
html_static_path = ['_static']
