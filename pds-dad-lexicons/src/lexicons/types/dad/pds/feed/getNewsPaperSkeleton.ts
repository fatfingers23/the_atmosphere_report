import type {} from "@atcute/lexicons";
import * as v from "@atcute/lexicons/validations";
import type {} from "@atcute/lexicons/ambient";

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
        return /*#__PURE__*/ v.array(newsPaperItemSchema);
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
const _newsPaperItemSchema = /*#__PURE__*/ v.object({
  $type: /*#__PURE__*/ v.optional(
    /*#__PURE__*/ v.literal("dad.pds.feed.getNewsPaperSkeleton#newsPaperItem"),
  ),
  /**
   * @maxLength 19
   */
  additionalUris: /*#__PURE__*/ v.optional(
    /*#__PURE__*/ v.constrain(
      /*#__PURE__*/ v.array(/*#__PURE__*/ v.resourceUriString()),
      [/*#__PURE__*/ v.arrayLength(0, 19)],
    ),
  ),
  post: /*#__PURE__*/ v.resourceUriString(),
});

type main$schematype = typeof _mainSchema;
type newsPaperItem$schematype = typeof _newsPaperItemSchema;

export interface mainSchema extends main$schematype {}
export interface newsPaperItemSchema extends newsPaperItem$schematype {}

export const mainSchema = _mainSchema as mainSchema;
export const newsPaperItemSchema = _newsPaperItemSchema as newsPaperItemSchema;

export interface NewsPaperItem extends v.InferInput<
  typeof newsPaperItemSchema
> {}

export interface $params extends v.InferInput<mainSchema["params"]> {}
export interface $output extends v.InferXRPCBodyInput<mainSchema["output"]> {}

declare module "@atcute/lexicons/ambient" {
  interface XRPCQueries {
    "dad.pds.feed.getNewsPaperSkeleton": mainSchema;
  }
}
