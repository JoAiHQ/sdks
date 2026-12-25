import type {
  CourseContent,
  CourseCreateInput,
  CourseEnrollment,
  CourseEnrollmentCreateInput,
  CourseEnrollmentListParams,
  CourseEnrollmentUpdateInput,
  CourseListParams,
  CoursePlayback,
  CourseProgress,
  CourseProgressInput,
  CourseRecord,
  CourseUpdateInput,
  CourseVideo,
  CourseVideoCreateInput,
  IHttpService,
  PublicCourse,
} from '@joai/core'

export class CoursesResource {
  constructor(private readonly http: IHttpService) {}

  list(params: CourseListParams = {}) {
    return this.http.get<CourseRecord[]>(`courses${query(params)}`)
  }

  get(id: string) {
    return this.http.get<CourseRecord | PublicCourse>(`courses/${encodeURIComponent(id)}`)
  }

  create(data: CourseCreateInput) {
    return this.http.post<CourseRecord>('courses', data)
  }

  update(id: string, data: CourseUpdateInput) {
    return this.http.patch<CourseRecord>(`courses/${encodeURIComponent(id)}`, data)
  }

  delete(id: string) {
    return this.http.delete<void>(`courses/${encodeURIComponent(id)}`)
  }

  publish(id: string) {
    return this.http.post<CourseRecord>(`courses/${encodeURIComponent(id)}/publish`, {})
  }

  archive(id: string) {
    return this.http.post<CourseRecord>(`courses/${encodeURIComponent(id)}/archive`, {})
  }

  createVideo(data: CourseVideoCreateInput = {}) {
    return this.http.post<CourseVideo>('course-videos', data)
  }

  getVideo(id: string) {
    return this.http.get<CourseVideo>(`course-videos/${encodeURIComponent(id)}`)
  }

  deleteVideo(id: string, force = false) {
    return this.http.delete<void>(`course-videos/${encodeURIComponent(id)}${force ? '?force=1' : ''}`)
  }

  completeFakeUpload(id: string) {
    return this.http.post<CourseVideo>(`course-videos/${encodeURIComponent(id)}/fake-upload`, {})
  }

  enrollments(params: CourseEnrollmentListParams = {}) {
    return this.http.get<CourseEnrollment[]>(`course-enrollments${query(params)}`)
  }

  showEnrollment(id: string) {
    return this.http.get<CourseEnrollment>(`course-enrollments/${encodeURIComponent(id)}`)
  }

  courseEnrollments(courseId: string, params: { limit?: number; page?: number } = {}) {
    return this.http.get<CourseEnrollment[]>(`courses/${encodeURIComponent(courseId)}/enrollments${query(params)}`)
  }

  createEnrollment(courseId: string, data: CourseEnrollmentCreateInput) {
    return this.http.post<CourseEnrollment>(`courses/${encodeURIComponent(courseId)}/enrollments`, data)
  }

  updateEnrollment(id: string, data: CourseEnrollmentUpdateInput) {
    return this.http.patch<CourseEnrollment>(`course-enrollments/${encodeURIComponent(id)}`, data)
  }

  revokeEnrollment(id: string) {
    return this.http.delete<void>(`course-enrollments/${encodeURIComponent(id)}`)
  }

  playback(enrollmentId: string, lessonKey: string) {
    return this.http.post<CoursePlayback>(
      `course-enrollments/${encodeURIComponent(enrollmentId)}/lessons/${encodeURIComponent(lessonKey)}/playback`,
      {},
    )
  }

  updateProgress(enrollmentId: string, lessonKey: string, data: CourseProgressInput) {
    return this.http.put<CourseProgress>(
      `course-enrollments/${encodeURIComponent(enrollmentId)}/lessons/${encodeURIComponent(lessonKey)}/progress`,
      data,
    )
  }
}

export type { CourseContent }

function query(params: Record<string, unknown>): string {
  const entries = Object.entries(params).filter(([, value]) => value !== undefined && value !== null && value !== '')
  return entries.length > 0 ? `?${new URLSearchParams(entries.map(([key, value]) => [key, String(value)])).toString()}` : ''
}
