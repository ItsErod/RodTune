const NEW_HOST = "fpstune.erod.dev";
const OLD_HOST = "rodtune.erod.dev";

export async function onRequest(context: { request: Request; next: () => Promise<Response> }): Promise<Response> {
  const url = new URL(context.request.url);
  if (url.hostname === OLD_HOST) {
    url.hostname = NEW_HOST;
    return Response.redirect(url.toString(), 301);
  }
  return context.next();
}
