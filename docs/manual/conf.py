import tomllib

def read_version() -> str:
    with open("../../Cargo.toml","rb") as file:
        manifest = tomllib.load(file)
        return manifest["workspace"]["package"]["version"]

copyright = '2026, Wakunguma Kalimukwa'
author = 'Wakunguma Kalimukwa'
release = read_version()
project = 'Mukwa User Manual'
version = release
language = 'en'

extensions = []

templates_path = ['_templates']
exclude_patterns = ['_build', 'Thumbs.db', '.DS_Store','.venv']

html_theme = 'furo'
html_title = f'Mukwa {version} Manual'
html_static_path = ['_static']
