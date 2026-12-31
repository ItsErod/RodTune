import product from "../../product.json" with { type: "json" };

// Change product.json to rename the product later. Keep this file as the web entry point.
export const PRODUCT_NAME = product.name;
export const EXE_NAME = product.exeName;
export const SITE_ORIGIN = product.siteOrigin;
export const DOWNLOAD_URL = product.downloadUrl;
export const SETUP_URL = "https://github.com/ItsErod/RodTune/releases/latest/download/FPSTune-Setup.exe";
export const APP_VERSION = "3.0.1";
