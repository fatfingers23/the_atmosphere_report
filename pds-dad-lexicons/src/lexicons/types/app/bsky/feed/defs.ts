import type {} from "@atcute/lexicons";
import * as v from "@atcute/lexicons/validations";

const _skeletonFeedPostSchema = /*#__PURE__*/ v.object({
  $type: /*#__PURE__*/ v.optional(
    /*#__PURE__*/ v.literal("app.bsky.feed.defs#skeletonFeedPost"),
  ),
  /**
   * Context that will be passed through to client and may be passed to feed generator back alongside interactions.
   * @maxLength 2000
   */
  feedContext: /*#__PURE__*/ v.optional(
    /*#__PURE__*/ v.constrain(/*#__PURE__*/ v.string(), [
      /*#__PURE__*/ v.stringLength(0, 2000),
    ]),
  ),
  post: /*#__PURE__*/ v.resourceUriString(),
  get reason() {
    return /*#__PURE__*/ v.optional(
      /*#__PURE__*/ v.variant([
        skeletonReasonPinSchema,
        skeletonReasonRepostSchema,
      ]),
    );
  },
});
const _skeletonReasonPinSchema = /*#__PURE__*/ v.object({
  $type: /*#__PURE__*/ v.optional(
    /*#__PURE__*/ v.literal("app.bsky.feed.defs#skeletonReasonPin"),
  ),
});
const _skeletonReasonRepostSchema = /*#__PURE__*/ v.object({
  $type: /*#__PURE__*/ v.optional(
    /*#__PURE__*/ v.literal("app.bsky.feed.defs#skeletonReasonRepost"),
  ),
  repost: /*#__PURE__*/ v.resourceUriString(),
});

type skeletonFeedPost$schematype = typeof _skeletonFeedPostSchema;
type skeletonReasonPin$schematype = typeof _skeletonReasonPinSchema;
type skeletonReasonRepost$schematype = typeof _skeletonReasonRepostSchema;

export interface skeletonFeedPostSchema extends skeletonFeedPost$schematype {}
export interface skeletonReasonPinSchema extends skeletonReasonPin$schematype {}
export interface skeletonReasonRepostSchema extends skeletonReasonRepost$schematype {}

export const skeletonFeedPostSchema =
  _skeletonFeedPostSchema as skeletonFeedPostSchema;
export const skeletonReasonPinSchema =
  _skeletonReasonPinSchema as skeletonReasonPinSchema;
export const skeletonReasonRepostSchema =
  _skeletonReasonRepostSchema as skeletonReasonRepostSchema;

export interface SkeletonFeedPost extends v.InferInput<
  typeof skeletonFeedPostSchema
> {}
export interface SkeletonReasonPin extends v.InferInput<
  typeof skeletonReasonPinSchema
> {}
export interface SkeletonReasonRepost extends v.InferInput<
  typeof skeletonReasonRepostSchema
> {}
