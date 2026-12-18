// Inline SVG icon data bundled at build time (no runtime icon library).
// Source: Streamline and Unicons icon sets (Iconify).
export interface IconData {
    width: number
    height: number
    body: string
}

export const icons: Record<string, IconData> = {
    "streamline:user-circle-single-solid": {
        "width": 14,
        "height": 14,
        "body": "<path fill=\"currentColor\" fill-rule=\"evenodd\" d=\"M14 7a6.98 6.98 0 0 1-1.941 4.838A6.98 6.98 0 0 1 7.02 14h-.04a6.98 6.98 0 0 1-5.039-2.162A7 7 0 1 1 14 7m-2.757 3.5A5.49 5.49 0 0 0 7 8.5a5.49 5.49 0 0 0-4.243 2A5.49 5.49 0 0 0 7 12.5a5.49 5.49 0 0 0 4.243-2M7 7.5a2.5 2.5 0 1 0 0-5a2.5 2.5 0 0 0 0 5\" clip-rule=\"evenodd\"/>"
    },
    "streamline:star-1-solid": {
        "width": 14,
        "height": 14,
        "body": "<path fill=\"currentColor\" fill-rule=\"evenodd\" d=\"M7 .277a1.04 1.04 0 0 0-.94.596L4.472 4.078l-.012.023l-.005.002l-.018.002l-3.496.518a1.04 1.04 0 0 0-.617 1.788L2.883 8.88l.006.005a.03.03 0 0 1 .009.027v.004l-.61 3.568v.001a1.05 1.05 0 0 0 1.526 1.107l3.15-1.665a.1.1 0 0 1 .072 0l3.15 1.664a1.049 1.049 0 0 0 1.527-1.106l-.61-3.57v-.003q-.002-.007 0-.014l.008-.013l.006-.005l2.559-2.47a1.04 1.04 0 0 0-.617-1.787l-3.496-.518l-.023-.004l-.003-.004l-.009-.019L7.94.873A1.04 1.04 0 0 0 7 .277\" clip-rule=\"evenodd\"/>"
    },
    "streamline:star-1": {
        "width": 14,
        "height": 14,
        "body": "<path fill=\"none\" stroke=\"currentColor\" stroke-linecap=\"round\" stroke-linejoin=\"round\" d=\"M7.49 1.09L9.08 4.3a.51.51 0 0 0 .41.3l3.51.52a.54.54 0 0 1 .3.93l-2.53 2.51a.53.53 0 0 0-.16.48l.61 3.53a.55.55 0 0 1-.8.58l-3.16-1.67a.59.59 0 0 0-.52 0l-3.16 1.67a.55.55 0 0 1-.8-.58L3.39 9a.53.53 0 0 0-.16-.48L.67 6.05A.54.54 0 0 1 1 5.12l3.51-.52a.51.51 0 0 0 .41-.3l1.59-3.21a.54.54 0 0 1 .98 0\"/>"
    },
    "streamline:add-square-solid": {
        "width": 14,
        "height": 14,
        "body": "<path fill=\"currentColor\" fill-rule=\"evenodd\" d=\"M0 3.5A3.5 3.5 0 0 1 3.5 0h7A3.5 3.5 0 0 1 14 3.5v7a3.5 3.5 0 0 1-3.5 3.5h-7A3.5 3.5 0 0 1 0 10.5zm7-.25a.75.75 0 0 1 .75.75v2.25H10a.75.75 0 0 1 0 1.5H7.75V10a.75.75 0 0 1-1.5 0V7.75H4a.75.75 0 0 1 0-1.5h2.25V4A.75.75 0 0 1 7 3.25\" clip-rule=\"evenodd\"/>"
    },
    "streamline:delete-1-solid": {
        "width": 14,
        "height": 14,
        "body": "<path fill=\"currentColor\" fill-rule=\"evenodd\" d=\"M1.707.293A1 1 0 0 0 .293 1.707L5.586 7L.293 12.293a1 1 0 1 0 1.414 1.414L7 8.414l5.293 5.293a1 1 0 0 0 1.414-1.414L8.414 7l5.293-5.293A1 1 0 0 0 12.293.293L7 5.586z\" clip-rule=\"evenodd\"/>"
    },
    "uil:comment-alt-message": {
        "width": 24,
        "height": 24,
        "body": "<path fill=\"currentColor\" d=\"M17 7H7a1 1 0 0 0 0 2h10a1 1 0 0 0 0-2m0 4H7a1 1 0 0 0 0 2h10a1 1 0 0 0 0-2m2-9H5a3 3 0 0 0-3 3v10a3 3 0 0 0 3 3h11.59l3.7 3.71A1 1 0 0 0 21 22a.84.84 0 0 0 .38-.08A1 1 0 0 0 22 21V5a3 3 0 0 0-3-3m1 16.59l-2.29-2.3A1 1 0 0 0 17 16H5a1 1 0 0 1-1-1V5a1 1 0 0 1 1-1h14a1 1 0 0 1 1 1Z\"/>"
    }
}
