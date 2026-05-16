import type {} from "@atcute/lexicons";
import * as v from "@atcute/lexicons/validations";
import type {} from "@atcute/lexicons/ambient";
import * as AppBskyFeedDefs from "../../../app/bsky/feed/defs.js";

const _mainSchema = /*#__PURE__*/ v.query("dad.pds.feed.getNewsPaperSkeleton", {
  params: /*#__PURE__*/ v.object({
    cursor: /*#__PURE__*/ v.optional(/*#__PURE__*/ v.string()),
    /**
     * Reference to the user's profile
     */
    feed: /*#__PURE__*/ v.actorIdentifierString(),
    /**
     * @minimum 1
     * @maximum 100
     * @default 50
     */
    limit: /*#__PURE__*/ v.optional(
      /*#__PURE__*/ v.constrain(/*#__PURE__*/ v.integer(), [
        /*#__PURE__*/ v.integerRange(1, 100),
      ]),
      50,
    ),
  }),
  output: {
    type: "lex",
    schema: /*#__PURE__*/ v.object({
      cursor: /*#__PURE__*/ v.optional(/*#__PURE__*/ v.string()),
      get feed() {
        return /*#__PURE__*/ v.array(AppBskyFeedDefs.skeletonFeedPostSchema);
      },
      /**
       * Unique identifier per request that may be passed back alongside interactions.
       * @maxLength 100
       */
      reqId: /*#__PURE__*/ v.optional(
        /*#__PURE__*/ v.constrain(/*#__PURE__*/ v.string(), [
          /*#__PURE__*/ v.stringLength(0, 100),
        ]),
      ),
    }),
  },
});

type main$schematype = typeof _mainSchema;

export interface mainSchema extends main$schematype {}

export const mainSchema = _mainSchema as mainSchema;

export interface $params extends v.InferInput<mainSchema["params"]> {}
export interface $output extends v.InferXRPCBodyInput<mainSchema["output"]> {}

declare module "@atcute/lexicons/ambient" {
  interface XRPCQueries {
    "dad.pds.feed.getNewsPaperSkeleton": mainSchema;
  }
}
