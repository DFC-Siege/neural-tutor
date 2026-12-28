export type LessonLocation = {
  inquiry_id: string
  chapter_id: string | null
  subject_id: string
}

export function locateLesson({ inquiry_id, chapter_id, subject_id }: LessonLocation) {
  const hash = `#${inquiry_id}`
  return chapter_id === null
    ? { name: 'subject', params: { subjectId: subject_id }, hash }
    : { name: 'chapter', params: { subjectId: subject_id, chapterId: chapter_id }, hash }
}

export type TeachingPlace =
  | { kind: 'chapter'; subject_id: string; chapter_id: string }
  | ({ kind: 'lesson' } & LessonLocation)

export function locateTeachingPlace(place: TeachingPlace) {
  return place.kind === 'lesson'
    ? locateLesson(place)
    : {
        name: 'chapter',
        params: { subjectId: place.subject_id, chapterId: place.chapter_id },
      }
}
